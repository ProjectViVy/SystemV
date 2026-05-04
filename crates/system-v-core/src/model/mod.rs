//! Dynamic dispatch layer for completion models.

pub mod fallback;
mod error;
mod streaming;
mod types;

pub use error::CompletionError;
pub use streaming::StreamingExt;
pub use types::{ContentBlock, StreamEvent, TokenUsage, UnifiedCompletionResponse};

use std::future::Future;
use std::pin::Pin;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// CompletionRequest — canonical request type
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Message {
    System { content: String },
    User { content: String },
    Assistant { content: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionRequest {
    pub chat_history: Vec<Message>,
    pub tools: Vec<ToolDefinition>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u64>,
    pub additional_params: Option<serde_json::Value>,
}

// ---------------------------------------------------------------------------
// CompletionModel — user-implementable trait
// ---------------------------------------------------------------------------

/// Trait for implementing custom completion models.
/// Implement this trait for your own model, then wrap it with `CompletionModelWrapper`.
pub trait CompletionModel: Send + Sync + Clone + 'static {
    fn completion(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<UnifiedCompletionResponse, CompletionError>> + Send>>;

    fn stream(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn futures::Stream<Item = Result<StreamEvent, CompletionError>> + Send>>;
}

// ---------------------------------------------------------------------------
// CompletionModelDyn — object-safe trait
// ---------------------------------------------------------------------------

pub trait CompletionModelDyn: Send + Sync {
    fn completion(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<UnifiedCompletionResponse, CompletionError>> + Send>>;

    fn stream(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn futures::Stream<Item = Result<StreamEvent, CompletionError>> + Send>>;
}

// ---------------------------------------------------------------------------
// CompletionModelWrapper — wraps any rig-core CompletionModel
// ---------------------------------------------------------------------------

pub struct CompletionModelWrapper<M> {
    inner: M,
}

impl<M> CompletionModelWrapper<M> {
    pub fn new(inner: M) -> Self {
        Self { inner }
    }

    pub fn inner(&self) -> &M {
        &self.inner
    }
}

// ---------------------------------------------------------------------------
// rig-core integration
// ---------------------------------------------------------------------------

fn to_rig_request(request: CompletionRequest) -> rig_core::completion::CompletionRequest {
    use rig_core::completion::message::{AssistantContent, Message as RigMessage, UserContent};
    use rig_core::completion::CompletionRequest as RigRequest;
    use rig_core::OneOrMany;

    let mut chat_history: Vec<RigMessage> = request
        .chat_history
        .into_iter()
        .map(|msg| match msg {
            Message::System { content } => RigMessage::System { content },
            Message::User { content } => RigMessage::User {
                content: OneOrMany::one(UserContent::text(content)),
            },
            Message::Assistant { content } => RigMessage::Assistant {
                id: None,
                content: OneOrMany::one(AssistantContent::text(content)),
            },
        })
        .collect();

    // Ensure at least one message
    if chat_history.is_empty() {
        chat_history.push(RigMessage::User {
            content: OneOrMany::one(UserContent::text("")),
        });
    }

    let tools = request
        .tools
        .into_iter()
        .map(|t| rig_core::completion::ToolDefinition {
            name: t.name,
            description: t.description,
            parameters: t.parameters,
        })
        .collect();

    let first = chat_history.remove(0);
    let rest = chat_history;

    RigRequest {
        model: None,
        preamble: None,
        chat_history: OneOrMany::many(std::iter::once(first).chain(rest))
            .expect("non-empty chat history"),
        documents: Vec::new(),
        tools,
        temperature: request.temperature,
        max_tokens: request.max_tokens,
        tool_choice: None,
        additional_params: request.additional_params,
        output_schema: None,
    }
}

fn from_rig_response<R: serde::Serialize + rig_core::completion::GetTokenUsage>(
    response: rig_core::completion::CompletionResponse<R>,
) -> UnifiedCompletionResponse {
    use rig_core::message::AssistantContent;

    let content: Vec<ContentBlock> = response
        .choice
        .into_iter()
        .map(|item| match item {
            AssistantContent::Text(text) => ContentBlock::Text { text: text.text },
            AssistantContent::ToolCall(tc) => ContentBlock::ToolCall {
                id: tc.id,
                name: tc.function.name,
                arguments: tc.function.arguments,
            },
            AssistantContent::Reasoning(r) => {
                let text = r
                    .content
                    .into_iter()
                    .map(|rc| match rc {
                        rig_core::message::ReasoningContent::Text { text, .. } => text,
                        rig_core::message::ReasoningContent::Encrypted(s) => s,
                        rig_core::message::ReasoningContent::Redacted { data } => data,
                        rig_core::message::ReasoningContent::Summary(s) => s,
                        _ => String::new(),
                    })
                    .collect::<Vec<_>>()
                    .join("");
                ContentBlock::Reasoning { id: r.id, text }
            }
            AssistantContent::Image(_) => ContentBlock::Text {
                text: "[image]".to_string(),
            },
        })
        .collect();

    let usage = TokenUsage {
        input_tokens: response.usage.input_tokens,
        output_tokens: response.usage.output_tokens,
        total_tokens: response.usage.total_tokens,
        cached_input_tokens: response.usage.cached_input_tokens,
    };

    let raw_response =
        serde_json::to_value(&response.raw_response).unwrap_or(serde_json::Value::Null);

    UnifiedCompletionResponse {
        id: response.message_id,
        model: String::new(),
        content,
        usage,
        raw_response,
    }
}

impl<M> CompletionModelDyn for CompletionModelWrapper<M>
where
    M: rig_core::completion::CompletionModel + Send + Sync + 'static,
    M::Response: serde::Serialize + rig_core::completion::GetTokenUsage,
{
    fn completion(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<UnifiedCompletionResponse, CompletionError>> + Send>>
    {
        let inner = self.inner.clone();
        let rig_request = to_rig_request(request);
        Box::pin(async move {
            let response = inner
                .completion(rig_request)
                .await
                .map_err(|e| CompletionError::ProviderError(e.to_string()))?;
            Ok(from_rig_response(response))
        })
    }

    fn stream(
        &self,
        request: CompletionRequest,
    ) -> Pin<Box<dyn futures::Stream<Item = Result<StreamEvent, CompletionError>> + Send>> {
        let inner = self.inner.clone();
        let rig_request = to_rig_request(request);
        Box::pin(async_stream::stream! {
            let stream = inner
                .stream(rig_request)
                .await
                .map_err(|e| CompletionError::ProviderError(e.to_string()))?;

            use futures::StreamExt;
            use streaming::StreamingExt;
            let mapped = stream.into_stream_events();
            futures::pin_mut!(mapped);
            while let Some(event) = mapped.next().await {
                yield Ok(event);
            }
        })
    }
}
