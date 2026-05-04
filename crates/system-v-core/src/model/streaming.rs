//! Streaming type erasure: converts rig-core's `StreamedAssistantContent<R>` to `StreamEvent`.

use futures::Stream;
use rig_core::streaming::{StreamedAssistantContent, ToolCallDeltaContent};
use rig_core::completion::{CompletionError as RigCompletionError, GetTokenUsage};

use super::types::{StreamEvent, TokenUsage, UnifiedCompletionResponse};
use super::error::CompletionError;

/// Convert a rig-core `CompletionError` to our `CompletionError`.
fn convert_error(e: RigCompletionError) -> CompletionError {
    CompletionError::ProviderError(e.to_string())
}

/// Convert rig-core `Usage` to our `TokenUsage`.
fn convert_usage(usage: Option<rig_core::completion::Usage>) -> TokenUsage {
    match usage {
        Some(u) => TokenUsage {
            input_tokens: u.input_tokens,
            output_tokens: u.output_tokens,
            total_tokens: u.total_tokens,
            cached_input_tokens: u.cached_input_tokens,
        },
        None => TokenUsage::default(),
    }
}

/// Convert a rig-core `StreamedAssistantContent<R>` to our `StreamEvent`.
pub fn convert_stream_event<R: Clone + GetTokenUsage + serde::Serialize>(
    result: Result<StreamedAssistantContent<R>, RigCompletionError>,
) -> StreamEvent {
    match result {
        Ok(chunk) => match chunk {
            StreamedAssistantContent::Text(text) => StreamEvent::ContentDelta {
                text: text.text,
            },

            StreamedAssistantContent::ToolCall {
                tool_call,
                internal_call_id: _,
            } => StreamEvent::ToolCall {
                id: tool_call.id,
                name: tool_call.function.name,
                arguments: tool_call.function.arguments,
            },

            StreamedAssistantContent::ToolCallDelta {
                id,
                internal_call_id: _,
                content,
            } => {
                let (name, arguments_delta) = match content {
                    ToolCallDeltaContent::Name(n) => (n, String::new()),
                    ToolCallDeltaContent::Delta(d) => (String::new(), d),
                };
                StreamEvent::ToolCallDelta {
                    id,
                    name,
                    arguments_delta,
                }
            }

            StreamedAssistantContent::Reasoning(r) => {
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
                StreamEvent::Reasoning { id: r.id, text }
            }

            StreamedAssistantContent::ReasoningDelta { id, reasoning } => {
                StreamEvent::ReasoningDelta {
                    id,
                    text: reasoning,
                }
            }

            StreamedAssistantContent::Final(response) => {
                let usage = convert_usage(response.token_usage());
                let raw_response =
                    serde_json::to_value(&response).unwrap_or(serde_json::Value::Null);

                StreamEvent::Done {
                    response: UnifiedCompletionResponse {
                        id: None,
                        model: String::new(),
                        content: Vec::new(),
                        usage,
                        raw_response,
                    },
                }
            }
        },

        Err(e) => StreamEvent::Error {
            error: convert_error(e),
        },
    }
}

/// Extension trait to convert a rig-core streaming result into a `StreamEvent` stream.
pub trait StreamingExt<R: Clone + GetTokenUsage + serde::Serialize> {
    fn into_stream_events(self) -> impl Stream<Item = StreamEvent> + Send;
}

impl<S, R> StreamingExt<R> for S
where
    S: Stream<Item = Result<StreamedAssistantContent<R>, RigCompletionError>> + Send + 'static,
    R: Clone + GetTokenUsage + serde::Serialize + Send + 'static,
{
    fn into_stream_events(self) -> impl Stream<Item = StreamEvent> + Send {
        use futures::StreamExt;
        self.map(convert_stream_event)
    }
}
