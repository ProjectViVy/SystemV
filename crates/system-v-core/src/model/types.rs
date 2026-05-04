use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// TokenUsage
// ---------------------------------------------------------------------------

/// Token usage statistics for a completion request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
    pub cached_input_tokens: u64,
}

// ---------------------------------------------------------------------------
// ContentBlock — unified assistant content
// ---------------------------------------------------------------------------

/// A single block of assistant content in a completion response.
///
/// Maps to rig-core's `AssistantContent` enum variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContentBlock {
    Text {
        text: String,
    },
    ToolCall {
        id: String,
        name: String,
        arguments: serde_json::Value,
    },
    Reasoning {
        id: Option<String>,
        text: String,
    },
}

// ---------------------------------------------------------------------------
// UnifiedCompletionResponse
// ---------------------------------------------------------------------------

/// A provider-agnostic completion response.
///
/// Replaces rig-core's generic `CompletionResponse<T>` by erasing the
/// provider-specific raw response type into `serde_json::Value`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedCompletionResponse {
    /// Provider-assigned message ID (e.g. OpenAI `msg_` ID).
    pub id: Option<String>,
    /// Model identifier that produced this response.
    pub model: String,
    /// Content blocks returned by the model.
    pub content: Vec<ContentBlock>,
    /// Token usage for this request.
    pub usage: TokenUsage,
    /// The raw provider-specific response, preserved as JSON.
    pub raw_response: serde_json::Value,
}

// ---------------------------------------------------------------------------
// StreamEvent — unified streaming events
// ---------------------------------------------------------------------------

/// A streaming event from a completion model.
///
/// Maps to rig-core's `StreamedAssistantContent<R>` variants, with all
/// provider-specific types erased.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    /// A text content delta.
    ContentDelta { text: String },

    /// A complete tool call (name + parsed arguments).
    ToolCall {
        id: String,
        name: String,
        arguments: serde_json::Value,
    },

    /// A partial tool call update (name or argument fragment).
    ToolCallDelta {
        id: String,
        name: String,
        arguments_delta: String,
    },

    /// A complete reasoning block.
    Reasoning { id: Option<String>, text: String },

    /// A partial reasoning text delta.
    ReasoningDelta { id: Option<String>, text: String },

    /// Token usage update mid-stream.
    UsageUpdate { tokens: u32 },

    /// Provider-assigned message ID.
    MessageId { id: String },

    /// The stream has completed; includes the final aggregated response.
    Done { response: UnifiedCompletionResponse },

    /// An error occurred during streaming.
    Error { error: super::CompletionError },
}
