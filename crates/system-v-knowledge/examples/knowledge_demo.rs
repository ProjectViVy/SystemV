//! Knowledge base demonstration.

use system_v_knowledge::knowledge::{Document, DocumentLoader, KnowledgeBase, FixedSizeChunker, KnowledgeError};

// Simple text loader for demo
struct TextLoader {
    texts: Vec<(String, String)>, // (source, content)
}

impl TextLoader {
    fn new() -> Self {
        Self { texts: Vec::new() }
    }

    fn add(&mut self, source: &str, content: &str) {
        self.texts.push((source.to_string(), content.to_string()));
    }
}

impl DocumentLoader for TextLoader {
    fn load(&self) -> Result<Vec<Document>, KnowledgeError> {
        Ok(self.texts.iter().map(|(source, content)| Document {
            content: content.clone(),
            metadata: serde_json::json!({}),
            source: source.clone(),
        }).collect())
    }
}

fn main() {
    println!("=== Knowledge Demo ===\n");

    // Create knowledge base with chunker
    let chunker = FixedSizeChunker::new(100, 10);
    let mut kb = KnowledgeBase::new(chunker);

    // Add a loader with documents
    let mut loader = TextLoader::new();
    loader.add("rust-intro", "Rust is a systems programming language focused on safety, speed, and concurrency.");
    loader.add("rust-memory", "Rust's ownership system ensures memory safety without garbage collection.");
    loader.add("rust-concurrency", "Rust prevents data races at compile time through its ownership model.");
    kb.add_loader(loader);

    // Load and chunk documents
    println!("Loading and chunking documents...");
    kb.load_and_chunk().unwrap();

    println!("Documents loaded: {}", kb.documents().len());
    println!("Chunks created: {}", kb.chunks().len());

    // Show chunks
    println!("\nChunks:");
    for (i, chunk) in kb.chunks().iter().enumerate() {
        println!("  {}. [{}] {}", i + 1, chunk.source, chunk.content);
    }

    println!("\n=== Demo Complete ===");
}
