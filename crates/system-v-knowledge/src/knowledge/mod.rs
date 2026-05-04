//! Knowledge base with document loaders and chunking strategies.

use serde::{Deserialize, Serialize};

/// A document with content and metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub content: String,
    pub metadata: serde_json::Value,
    pub source: String,
}

/// A chunk of a document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentChunk {
    pub content: String,
    pub metadata: serde_json::Value,
    pub index: usize,
    pub source: String,
}

/// Error types for knowledge operations.
#[derive(Debug, thiserror::Error)]
pub enum KnowledgeError {
    #[error("Load error: {0}")]
    LoadError(String),
    #[error("Chunk error: {0}")]
    ChunkError(String),
}

/// Trait for document loaders.
pub trait DocumentLoader: Send + Sync {
    /// Load documents from a source.
    fn load(&self) -> Result<Vec<Document>, KnowledgeError>;
}

/// Loader for plain text files.
pub struct TextLoader {
    pub path: String,
}

impl TextLoader {
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }
}

impl DocumentLoader for TextLoader {
    fn load(&self) -> Result<Vec<Document>, KnowledgeError> {
        let content = std::fs::read_to_string(&self.path)
            .map_err(|e| KnowledgeError::LoadError(e.to_string()))?;

        Ok(vec![Document {
            content,
            metadata: serde_json::json!({ "loader": "text" }),
            source: self.path.clone(),
        }])
    }
}

/// Loader for markdown files.
pub struct MarkdownLoader {
    pub path: String,
}

impl MarkdownLoader {
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }
}

impl DocumentLoader for MarkdownLoader {
    fn load(&self) -> Result<Vec<Document>, KnowledgeError> {
        let content = std::fs::read_to_string(&self.path)
            .map_err(|e| KnowledgeError::LoadError(e.to_string()))?;

        Ok(vec![Document {
            content,
            metadata: serde_json::json!({ "loader": "markdown" }),
            source: self.path.clone(),
        }])
    }
}

/// Trait for chunking strategies.
pub trait ChunkingStrategy: Send + Sync {
    /// Split a document into chunks.
    fn chunk(&self, document: &Document) -> Result<Vec<DocumentChunk>, KnowledgeError>;
}

/// Fixed-size chunking with overlap.
pub struct FixedSizeChunker {
    pub chunk_size: usize,
    pub overlap: usize,
}

impl FixedSizeChunker {
    pub fn new(chunk_size: usize, overlap: usize) -> Self {
        Self {
            chunk_size,
            overlap,
        }
    }
}

impl ChunkingStrategy for FixedSizeChunker {
    fn chunk(&self, document: &Document) -> Result<Vec<DocumentChunk>, KnowledgeError> {
        let chars: Vec<char> = document.content.chars().collect();
        let mut chunks = Vec::new();
        let mut start = 0;
        let mut index = 0;

        while start < chars.len() {
            let end = std::cmp::min(start + self.chunk_size, chars.len());
            let chunk_content: String = chars[start..end].iter().collect();

            chunks.push(DocumentChunk {
                content: chunk_content,
                metadata: document.metadata.clone(),
                index,
                source: document.source.clone(),
            });

            index += 1;
            start += self.chunk_size - self.overlap;
            if start >= chars.len() {
                break;
            }
            // Prevent infinite loop if overlap >= chunk_size
            if self.overlap >= self.chunk_size {
                start = end;
            }
        }

        Ok(chunks)
    }
}

/// Knowledge base that manages document loading and chunking.
pub struct KnowledgeBase {
    loaders: Vec<Box<dyn DocumentLoader>>,
    chunker: Box<dyn ChunkingStrategy>,
    documents: Vec<Document>,
    chunks: Vec<DocumentChunk>,
}

impl KnowledgeBase {
    pub fn new(chunker: impl ChunkingStrategy + 'static) -> Self {
        Self {
            loaders: Vec::new(),
            chunker: Box::new(chunker),
            documents: Vec::new(),
            chunks: Vec::new(),
        }
    }

    /// Add a document loader.
    pub fn add_loader(&mut self, loader: impl DocumentLoader + 'static) {
        self.loaders.push(Box::new(loader));
    }

    /// Load all documents from registered loaders.
    pub fn load(&mut self) -> Result<(), KnowledgeError> {
        for loader in &self.loaders {
            let docs = loader.load()?;
            self.documents.extend(docs);
        }
        Ok(())
    }

    /// Chunk all loaded documents.
    pub fn chunk(&mut self) -> Result<(), KnowledgeError> {
        self.chunks.clear();
        for doc in &self.documents {
            let chunks = self.chunker.chunk(doc)?;
            self.chunks.extend(chunks);
        }
        Ok(())
    }

    /// Load and chunk in one step.
    pub fn load_and_chunk(&mut self) -> Result<(), KnowledgeError> {
        self.load()?;
        self.chunk()?;
        Ok(())
    }

    /// Get all documents.
    pub fn documents(&self) -> &[Document] {
        &self.documents
    }

    /// Get all chunks.
    pub fn chunks(&self) -> &[DocumentChunk] {
        &self.chunks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_size_chunker() {
        let chunker = FixedSizeChunker::new(10, 2);
        let doc = Document {
            content: "Hello world, this is a test document with some content.".to_string(),
            metadata: serde_json::json!({}),
            source: "test.txt".to_string(),
        };

        let chunks = chunker.chunk(&doc).unwrap();
        assert!(!chunks.is_empty());
        assert!(chunks[0].content.len() <= 10);
    }

    #[test]
    fn test_knowledge_base() {
        let mut kb = KnowledgeBase::new(FixedSizeChunker::new(100, 10));
        kb.documents.push(Document {
            content: "Test content".to_string(),
            metadata: serde_json::json!({}),
            source: "test".to_string(),
        });
        kb.chunk().unwrap();
        assert!(!kb.chunks().is_empty());
    }
}
