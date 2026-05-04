//! Context compression demonstration.

use system_v_core::compression::{Message, RecentMessages, SummarizeOlder, CompressionStrategy};

fn main() {
    println!("=== Compression Demo ===\n");

    let messages = vec![
        Message { role: "system".into(), content: "You are helpful.".into(), token_count: 10 },
        Message { role: "user".into(), content: "Hello".into(), token_count: 5 },
        Message { role: "assistant".into(), content: "Hi there!".into(), token_count: 10 },
        Message { role: "user".into(), content: "How are you?".into(), token_count: 15 },
        Message { role: "assistant".into(), content: "I'm doing well!".into(), token_count: 20 },
    ];

    let total: usize = messages.iter().map(|m| m.token_count).sum();
    println!("Original messages: {} ({} tokens)", messages.len(), total);

    // Recent messages strategy
    let recent = RecentMessages::new(true);
    let compressed = recent.compress(&messages, 30);
    println!("\nRecent messages (max 30 tokens):");
    for msg in &compressed {
        println!("  [{}] {}", msg.role, msg.content);
    }

    // Summarize older strategy
    let summarizer = SummarizeOlder::new("Previous context:");
    let compressed = summarizer.compress(&messages, 30);
    println!("\nSummarized (max 30 tokens):");
    for msg in &compressed {
        println!("  [{}] {}", msg.role, msg.content);
    }

    println!("\n=== Demo Complete ===");
}
