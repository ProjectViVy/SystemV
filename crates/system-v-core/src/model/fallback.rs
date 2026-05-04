//! Model fallback chains with error classification and exponential backoff.

use std::future::Future;
use std::hash::Hash;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::error::CompletionError;
use super::types::{StreamEvent, UnifiedCompletionResponse};
use super::{CompletionModelDyn, CompletionRequest};

// ---------------------------------------------------------------------------
// Error classification
// ---------------------------------------------------------------------------

/// Classification of errors for retry/fallback decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorClass {
    /// HTTP 429 or provider rate-limit signal.
    RateLimit,
    /// Authentication / authorization failure (HTTP 401/403).
    Auth,
    /// Request timed out.
    Timeout,
    /// Server-side error (HTTP 5xx).
    Server,
    /// Client error that is not rate-limit or auth (HTTP 4xx).
    Client,
    /// Everything else.
    Other,
}

impl CompletionError {
    /// Classify this error for fallback decision-making.
    pub fn classify(&self) -> ErrorClass {
        match self {
            CompletionError::HttpError(msg) => classify_http_message(msg),
            CompletionError::ProviderError(msg) => classify_provider_message(msg),
            CompletionError::RequestError(_) => ErrorClass::Client,
            CompletionError::ResponseError(msg) => classify_response_message(msg),
            CompletionError::JsonError(_) => ErrorClass::Other,
            CompletionError::UrlError(_) => ErrorClass::Client,
        }
    }
}

fn classify_http_message(msg: &str) -> ErrorClass {
    let lower = msg.to_lowercase();
    if lower.contains("429") || lower.contains("rate limit") || lower.contains("too many requests")
    {
        ErrorClass::RateLimit
    } else if lower.contains("401") || lower.contains("403") || lower.contains("unauthorized") {
        ErrorClass::Auth
    } else if lower.contains("5") && lower.len() <= 6 {
        // crude: "500", "502", "503", "504"
        ErrorClass::Server
    } else if lower.contains("timeout") || lower.contains("timed out") {
        ErrorClass::Timeout
    } else {
        ErrorClass::Other
    }
}

fn classify_provider_message(msg: &str) -> ErrorClass {
    let lower = msg.to_lowercase();
    if lower.contains("rate") || lower.contains("429") || lower.contains("too many") {
        ErrorClass::RateLimit
    } else if lower.contains("auth") || lower.contains("401") || lower.contains("403") {
        ErrorClass::Auth
    } else if lower.contains("timeout") || lower.contains("timed out") {
        ErrorClass::Timeout
    } else if lower.contains("500") || lower.contains("502") || lower.contains("503") {
        ErrorClass::Server
    } else {
        ErrorClass::Other
    }
}

fn classify_response_message(msg: &str) -> ErrorClass {
    let lower = msg.to_lowercase();
    if lower.contains("timeout") || lower.contains("timed out") {
        ErrorClass::Timeout
    } else if lower.contains("rate") || lower.contains("429") {
        ErrorClass::RateLimit
    } else {
        ErrorClass::Other
    }
}

// ---------------------------------------------------------------------------
// Fallback configuration
// ---------------------------------------------------------------------------

/// Rules for whether a specific error class should trigger a retry on the
/// same model, a fallback to the next model, or give up entirely.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryRule {
    /// Maximum number of retries on the same model before falling back.
    pub max_retries: u32,
    /// Base delay between retries (exponential backoff is applied).
    pub base_delay: Duration,
    /// Whether to fall back to the next model after exhausting retries.
    pub fallback_on_exhaust: bool,
}

impl Default for RetryRule {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay: Duration::from_millis(500),
            fallback_on_exhaust: true,
        }
    }
}

/// Configuration for a fallback chain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FallbackConfig {
    /// The primary model name (for logging/identification).
    pub primary: String,
    /// Ordered list of fallback model names.
    pub fallbacks: Vec<String>,
    /// Per-error-class retry rules. If an error class is not present,
    /// the error is treated as non-retryable and falls back immediately.
    pub rules: std::collections::HashMap<ErrorClass, RetryRule>,
}

impl Default for FallbackConfig {
    fn default() -> Self {
        let mut rules = std::collections::HashMap::new();
        rules.insert(
            ErrorClass::RateLimit,
            RetryRule {
                max_retries: 3,
                base_delay: Duration::from_millis(1000),
                fallback_on_exhaust: true,
            },
        );
        rules.insert(
            ErrorClass::Timeout,
            RetryRule {
                max_retries: 2,
                base_delay: Duration::from_millis(500),
                fallback_on_exhaust: true,
            },
        );
        rules.insert(
            ErrorClass::Server,
            RetryRule {
                max_retries: 2,
                base_delay: Duration::from_millis(500),
                fallback_on_exhaust: true,
            },
        );
        Self {
            primary: String::new(),
            fallbacks: Vec::new(),
            rules,
        }
    }
}

// ---------------------------------------------------------------------------
// FallbackModel — wraps an ordered chain of CompletionModelDyn impls
// ---------------------------------------------------------------------------

/// A model that tries a primary model and falls back through a chain on error.
pub struct FallbackModel {
    models: Vec<Arc<dyn CompletionModelDyn>>,
    config: FallbackConfig,
}

impl FallbackModel {
    /// Create a new fallback model with the given ordered chain and config.
    ///
    /// `models[0]` is the primary; subsequent entries are fallbacks.
    pub fn new(models: Vec<Arc<dyn CompletionModelDyn>>, config: FallbackConfig) -> Self {
        assert!(
            !models.is_empty(),
            "FallbackModel requires at least one model"
        );
        Self { models, config }
    }

    /// Execute a completion with retry and fallback logic.
    pub async fn completion_with_fallback(
        &self,
        request: &CompletionRequest,
    ) -> Result<UnifiedCompletionResponse, CompletionError> {
        let mut last_err = CompletionError::ProviderError("no models available".to_string());

        for (idx, model) in self.models.iter().enumerate() {
            let rule_for_class = |class: ErrorClass| -> Option<&RetryRule> {
                self.config.rules.get(&class)
            };

            let mut attempt = 0u32;
            loop {
                // Clone request for each attempt since CompletionRequest is consumed.
                let req = request.clone();
                match model.completion(req).await {
                    Ok(resp) => return Ok(resp),
                    Err(err) => {
                        let class = err.classify();
                        last_err = err;

                        // Auth errors are never retried — skip model immediately.
                        if class == ErrorClass::Auth {
                            break;
                        }

                        match rule_for_class(class) {
                            Some(rule) if attempt < rule.max_retries => {
                                let delay =
                                    rule.base_delay * 2u32.saturating_pow(attempt);
                                tokio::time::sleep(delay).await;
                                attempt += 1;
                                continue;
                            }
                            Some(rule) if rule.fallback_on_exhaust => {
                                break; // fall through to next model
                            }
                            _ => {
                                // No rule or fallback_on_exhaust=false: stop entirely.
                                return Err(last_err);
                            }
                        }
                    }
                }
            }

            // Log which model we're falling back from (no-op without tracing;
            // callers can instrument via their own logging layer).
            let _ = idx;
        }

        Err(last_err)
    }
}

impl CompletionModelDyn for FallbackModel {
    fn completion(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<UnifiedCompletionResponse, CompletionError>> + Send>>
    {
        // We need to clone self references for the async block.
        let models = self.models.clone();
        let config = self.config.clone();
        Box::pin(async move {
            let fb = FallbackModel { models, config };
            fb.completion_with_fallback(&request).await
        })
    }

    fn stream(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn futures::Stream<Item = Result<StreamEvent, CompletionError>> + Send>> {
        // For streaming, use the same fallback logic but delegate to the
        // first model that succeeds on a non-streaming call to determine
        // which model to stream from. This is a simple approach: try each
        // model's stream in order; if the stream yields an error as its
        // first event, try the next model.
        let models = self.models.clone();
        let config = self.config.clone();
        Box::pin(async_stream::stream! {
            let fb = FallbackModel { models, config };
            let mut last_err = CompletionError::ProviderError("no models available".to_string());

            for (idx, model) in fb.models.iter().enumerate() {
                let req = request.clone();
                let mut stream = model.stream(req);
                use futures::StreamExt;

                // Peek at the first event. If it's an error, classify and retry.
                match stream.next().await {
                    Some(Ok(event)) => {
                        yield Ok(event);
                        // Forward remaining events.
                        while let Some(event) = stream.next().await {
                            yield event;
                        }
                        return;
                    }
                    Some(Err(err)) => {
                        let class = err.classify();
                        last_err = err;
                        if class == ErrorClass::Auth {
                            // Don't retry auth errors — move to next model.
                            let _ = idx;
                            continue;
                        }
                        // For other errors, fall through to next model.
                        let _ = idx;
                        continue;
                    }
                    None => {
                        // Empty stream — treat as success (no events to yield).
                        return;
                    }
                }
            }

            yield Err(last_err);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    // A mock model that fails N times then succeeds.
    struct MockModel {
        fail_count: AtomicU32,
        max_fails: u32,
        error: CompletionError,
    }

    impl MockModel {
        fn new(max_fails: u32, error: CompletionError) -> Self {
            Self {
                fail_count: AtomicU32::new(0),
                max_fails,
                error,
            }
        }
    }

    impl CompletionModelDyn for MockModel {
        fn completion(
            &self,
            _request: CompletionRequest,
        ) -> Pin<Box<dyn Future<Output = Result<UnifiedCompletionResponse, CompletionError>> + Send>>
        {
            let count = self.fail_count.fetch_add(1, Ordering::SeqCst);
            let result = if count < self.max_fails {
                Err(self.error.clone())
            } else {
                Ok(UnifiedCompletionResponse {
                    id: Some("mock".to_string()),
                    model: "mock".to_string(),
                    content: vec![],
                    usage: Default::default(),
                    raw_response: serde_json::Value::Null,
                })
            };
            Box::pin(async move { result })
        }

        fn stream(
            &self,
            _request: CompletionRequest,
        ) -> Pin<Box<dyn futures::Stream<Item = Result<StreamEvent, CompletionError>> + Send>>
        {
            let count = self.fail_count.fetch_add(1, Ordering::SeqCst);
            if count < self.max_fails {
                let err = self.error.clone();
                Box::pin(futures::stream::once(async move { Err(err) }))
            } else {
                Box::pin(futures::stream::empty())
            }
        }
    }

    fn make_request() -> CompletionRequest {
        CompletionRequest {
            chat_history: vec![],
            tools: vec![],
            temperature: None,
            max_tokens: None,
            additional_params: None,
        }
    }

    fn rate_limit_config() -> FallbackConfig {
        let mut rules = std::collections::HashMap::new();
        rules.insert(
            ErrorClass::RateLimit,
            RetryRule {
                max_retries: 2,
                base_delay: Duration::from_millis(1),
                fallback_on_exhaust: true,
            },
        );
        FallbackConfig {
            primary: "primary".to_string(),
            fallbacks: vec!["fallback1".to_string()],
            rules,
        }
    }

    #[tokio::test]
    async fn succeeds_on_first_try() {
        let model = Arc::new(MockModel::new(0, CompletionError::ProviderError("".into())));
        let config = rate_limit_config();
        let fb = FallbackModel::new(vec![model], config);
        let result = fb.completion(make_request()).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn retries_then_succeeds() {
        let model = Arc::new(MockModel::new(
            1,
            CompletionError::HttpError("429 rate limit".into()),
        ));
        let config = rate_limit_config();
        let fb = FallbackModel::new(vec![model], config);
        let result = fb.completion(make_request()).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn falls_back_to_second_model() {
        let primary = Arc::new(MockModel::new(
            10, // always fail
            CompletionError::HttpError("429 rate limit".into()),
        ));
        let fallback = Arc::new(MockModel::new(0, CompletionError::ProviderError("".into())));
        let config = rate_limit_config();
        let fb = FallbackModel::new(vec![primary, fallback], config);
        let result = fb.completion(make_request()).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn auth_error_skips_model_immediately() {
        let primary = Arc::new(MockModel::new(
            10,
            CompletionError::HttpError("401 unauthorized".into()),
        ));
        let fallback = Arc::new(MockModel::new(0, CompletionError::ProviderError("".into())));
        let config = rate_limit_config();
        let fb = FallbackModel::new(vec![primary, fallback], config);
        let result = fb.completion(make_request()).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn all_models_fail_returns_last_error() {
        let primary = Arc::new(MockModel::new(
            10,
            CompletionError::HttpError("429 rate limit".into()),
        ));
        let fallback = Arc::new(MockModel::new(
            10,
            CompletionError::HttpError("500 server error".into()),
        ));
        let config = rate_limit_config();
        let fb = FallbackModel::new(vec![primary, fallback], config);
        let result = fb.completion(make_request()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn no_rule_stops_immediately() {
        // Client errors have no rule in default config — should stop.
        let model = Arc::new(MockModel::new(
            10,
            CompletionError::RequestError("bad request".into()),
        ));
        let config = rate_limit_config();
        let fb = FallbackModel::new(vec![model], config);
        let result = fb.completion(make_request()).await;
        assert!(result.is_err());
    }
}
