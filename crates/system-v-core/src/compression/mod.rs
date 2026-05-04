//! Context window management and compression.

use serde::{Deserialize, Serialize};

/// Compression strategy.
pub trait CompressionStrategy: Send + Sync {
    /// Compress messages to fit within token limit.
    fn compress(&self, messages: &[Message], max_tokens: usize) -> Vec<Message>;
}

/// A message for compression purposes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub token_count: usize,
}

/// Strategy that keeps the most recent messages.
pub struct RecentMessages {
    pub keep_system: bool,
}

impl RecentMessages {
    pub fn new(keep_system: bool) -> Self {
        Self { keep_system }
    }
}

impl CompressionStrategy for RecentMessages {
    fn compress(&self, messages: &[Message], max_tokens: usize) -> Vec<Message> {
        let mut result = Vec::new();
        let mut token_count = 0;

        // Keep system messages if configured
        if self.keep_system {
            for msg in messages.iter().filter(|m| m.role == "system") {
                token_count += msg.token_count;
                result.push(msg.clone());
            }
        }

        // Add messages from the end until we hit the limit
        for msg in messages.iter().rev() {
            if msg.role == "system" && self.keep_system {
                continue;
            }
            if token_count + msg.token_count > max_tokens {
                break;
            }
            token_count += msg.token_count;
            result.push(msg.clone());
        }

        result.reverse();
        result
    }
}

/// Strategy that summarizes older messages.
pub struct SummarizeOlder {
    pub summary_prefix: String,
}

impl SummarizeOlder {
    pub fn new(summary_prefix: &str) -> Self {
        Self {
            summary_prefix: summary_prefix.to_string(),
        }
    }
}

impl CompressionStrategy for SummarizeOlder {
    fn compress(&self, messages: &[Message], max_tokens: usize) -> Vec<Message> {
        let total_tokens: usize = messages.iter().map(|m| m.token_count).sum();

        if total_tokens <= max_tokens {
            return messages.to_vec();
        }

        // Keep recent messages, summarize older ones
        let mut result = Vec::new();
        let mut token_count = 0;
        let mut summary_parts = Vec::new();

        // First pass: collect messages that fit
        for msg in messages.iter().rev() {
            if token_count + msg.token_count > max_tokens {
                // This message doesn't fit, summarize it
                summary_parts.push(format!("[{}]: {}", msg.role, msg.content));
            } else {
                token_count += msg.token_count;
                result.push(msg.clone());
            }
        }

        // Add summary message if there were old messages
        if !summary_parts.is_empty() {
            summary_parts.reverse();
            let summary = format!(
                "{} {}",
                self.summary_prefix,
                summary_parts.join("; ")
            );
            let token_count = summary.len() / 4; // rough estimate
            result.insert(
                0,
                Message {
                    role: "system".to_string(),
                    content: summary,
                    token_count,
                },
            );
        }

        result.reverse();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_messages() -> Vec<Message> {
        vec![
            Message {
                role: "system".to_string(),
                content: "You are helpful.".to_string(),
                token_count: 10,
            },
            Message {
                role: "user".to_string(),
                content: "Hello".to_string(),
                token_count: 5,
            },
            Message {
                role: "assistant".to_string(),
                content: "Hi there!".to_string(),
                token_count: 10,
            },
            Message {
                role: "user".to_string(),
                content: "How are you?".to_string(),
                token_count: 15,
            },
        ]
    }

    #[test]
    fn test_recent_messages() {
        let strategy = RecentMessages::new(true);
        let messages = make_messages();

        let compressed = strategy.compress(&messages, 30);
        assert!(compressed.len() <= messages.len());
    }

    #[test]
    fn test_summarize_older() {
        let strategy = SummarizeOlder::new("Previous context:");
        let messages = make_messages();

        let compressed = strategy.compress(&messages, 20);
        // Should have summary + recent messages
        assert!(!compressed.is_empty());
    }
}
