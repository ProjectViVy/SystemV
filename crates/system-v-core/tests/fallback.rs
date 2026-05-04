//! Integration tests for model fallback chains.

use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures::Stream;
use system_v_core::model::fallback::{ErrorClass, FallbackConfig, FallbackModel, RetryRule};
use system_v_core::model::{
    CompletionError, CompletionModelDyn, CompletionRequest, StreamEvent, UnifiedCompletionResponse,
};

// ---------------------------------------------------------------------------
// Mocks
// ---------------------------------------------------------------------------

/// A mock model that fails a configurable number of times, then succeeds.
struct FailThenSucceed {
    fail_count: AtomicU32,
    max_fails: u32,
    error: CompletionError,
}

impl FailThenSucceed {
    fn new(max_fails: u32, error: CompletionError) -> Arc<Self> {
        Arc::new(Self {
            fail_count: AtomicU32::new(0),
            max_fails,
            error,
        })
    }
}

impl CompletionModelDyn for FailThenSucceed {
    fn completion(
        &self,
        _request: CompletionRequest,
    ) -> Pin<Box<dyn std::future::Future<Output = Result<UnifiedCompletionResponse, CompletionError>> + Send>>
    {
        let count = self.fail_count.fetch_add(1, Ordering::SeqCst);
        let result = if count < self.max_fails {
            Err(self.error.clone())
        } else {
            Ok(UnifiedCompletionResponse {
                id: Some("ok".to_string()),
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
    ) -> Pin<Box<dyn Stream<Item = Result<StreamEvent, CompletionError>> + Send>> {
        let count = self.fail_count.fetch_add(1, Ordering::SeqCst);
        if count < self.max_fails {
            let err = self.error.clone();
            Box::pin(futures::stream::once(async move { Err(err) }))
        } else {
            Box::pin(futures::stream::empty())
        }
    }
}

/// A model that always succeeds.
fn always_ok() -> Arc<dyn CompletionModelDyn> {
    FailThenSucceed::new(0, CompletionError::ProviderError("".into()))
}

/// A model that always fails with a given error.
fn always_fail(error: CompletionError) -> Arc<dyn CompletionModelDyn> {
    FailThenSucceed::new(u32::MAX, error)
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

fn config_with_rate_limit(max_retries: u32) -> FallbackConfig {
    let mut rules = std::collections::HashMap::new();
    rules.insert(
        ErrorClass::RateLimit,
        RetryRule {
            max_retries,
            base_delay: Duration::from_millis(1), // fast for tests
            fallback_on_exhaust: true,
        },
    );
    FallbackConfig {
        primary: "primary".to_string(),
        fallbacks: vec!["fb1".to_string()],
        rules,
    }
}

// ---------------------------------------------------------------------------
// Error classification tests
// ---------------------------------------------------------------------------

#[test]
fn classify_rate_limit_429() {
    let err = CompletionError::HttpError("HTTP 429 Too Many Requests".into());
    assert_eq!(err.classify(), ErrorClass::RateLimit);
}

#[test]
fn classify_rate_limit_provider() {
    let err = CompletionError::ProviderError("rate limit exceeded".into());
    assert_eq!(err.classify(), ErrorClass::RateLimit);
}

#[test]
fn classify_auth_401() {
    let err = CompletionError::HttpError("HTTP 401 Unauthorized".into());
    assert_eq!(err.classify(), ErrorClass::Auth);
}

#[test]
fn classify_auth_403() {
    let err = CompletionError::ProviderError("403 forbidden".into());
    assert_eq!(err.classify(), ErrorClass::Auth);
}

#[test]
fn classify_timeout() {
    let err = CompletionError::ProviderError("request timed out".into());
    assert_eq!(err.classify(), ErrorClass::Timeout);
}

#[test]
fn classify_server_500() {
    let err = CompletionError::ProviderError("500 internal server error".into());
    assert_eq!(err.classify(), ErrorClass::Server);
}

#[test]
fn classify_client_request() {
    let err = CompletionError::RequestError("bad field".into());
    assert_eq!(err.classify(), ErrorClass::Client);
}

#[test]
fn classify_json_is_other() {
    let err = CompletionError::JsonError("parse fail".into());
    assert_eq!(err.classify(), ErrorClass::Other);
}

// ---------------------------------------------------------------------------
// Fallback chain integration tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn primary_succeeds_no_fallback() {
    let model = always_ok();
    let config = config_with_rate_limit(3);
    let fb = FallbackModel::new(vec![model], config);
    let result = fb.completion(make_request()).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn retry_then_succeed_on_rate_limit() {
    let model = FailThenSucceed::new(
        2,
        CompletionError::HttpError("429 rate limit".into()),
    );
    let config = config_with_rate_limit(3);
    let fb = FallbackModel::new(vec![model], config);
    let result = fb.completion(make_request()).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn exhaust_retries_then_fallback() {
    let primary = always_fail(CompletionError::HttpError("429 rate limit".into()));
    let fallback = always_ok();
    let config = config_with_rate_limit(2);
    let fb = FallbackModel::new(vec![primary, fallback], config);
    let result = fb.completion(make_request()).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn auth_error_skips_immediately() {
    let primary = always_fail(CompletionError::HttpError("401 unauthorized".into()));
    let fallback = always_ok();
    let config = config_with_rate_limit(3);
    let fb = FallbackModel::new(vec![primary, fallback], config);
    let result = fb.completion(make_request()).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn all_fail_returns_last_error() {
    let primary = always_fail(CompletionError::HttpError("429 rate limit".into()));
    let fallback = always_fail(CompletionError::HttpError("500 server error".into()));
    let config = config_with_rate_limit(1);
    let fb = FallbackModel::new(vec![primary, fallback], config);
    let result = fb.completion(make_request()).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn no_matching_rule_stops_immediately() {
    let model = always_fail(CompletionError::RequestError("bad".into()));
    let config = config_with_rate_limit(3); // only rate limit rule
    let fb = FallbackModel::new(vec![model], config);
    let result = fb.completion(make_request()).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn fallback_implements_completion_model_dyn() {
    // Verify FallbackModel can be used as a dyn CompletionModelDyn.
    let model: Arc<dyn CompletionModelDyn> = Arc::new(FallbackModel::new(
        vec![always_ok()],
        config_with_rate_limit(3),
    ));
    let result = model.completion(make_request()).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn three_model_chain() {
    let m1 = always_fail(CompletionError::HttpError("429".into()));
    let m2 = always_fail(CompletionError::HttpError("429".into()));
    let m3 = always_ok();

    let mut rules = std::collections::HashMap::new();
    rules.insert(
        ErrorClass::RateLimit,
        RetryRule {
            max_retries: 0, // no retries, just fallback
            base_delay: Duration::from_millis(1),
            fallback_on_exhaust: true,
        },
    );
    let config = FallbackConfig {
        primary: "m1".into(),
        fallbacks: vec!["m2".into(), "m3".into()],
        rules,
    };
    let fb = FallbackModel::new(vec![m1, m2, m3], config);
    let result = fb.completion(make_request()).await;
    assert!(result.is_ok());
}
