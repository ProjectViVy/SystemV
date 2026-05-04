//! Vector database abstraction for similarity search.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A vector with associated metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vector {
    pub id: String,
    pub embedding: Vec<f32>,
    pub metadata: serde_json::Value,
}

/// Result of a vector similarity query.
#[derive(Debug, Clone)]
pub struct QueryResult {
    pub vector: Vector,
    pub score: f32,
}

/// Error types for vector database operations.
#[derive(Debug, thiserror::Error)]
pub enum VectorDBError {
    #[error("Collection not found: {0}")]
    CollectionNotFound(String),
    #[error("Vector not found: {0}")]
    VectorNotFound(String),
    #[error("Storage error: {0}")]
    StorageError(String),
}

/// Trait for vector database implementations.
#[async_trait::async_trait]
pub trait VectorDB: Send + Sync {
    /// Create a new collection.
    async fn create_collection(&mut self, name: &str) -> Result<(), VectorDBError>;

    /// List all collections.
    async fn list_collections(&self) -> Result<Vec<String>, VectorDBError>;

    /// Insert a vector into a collection.
    async fn insert(
        &mut self,
        collection: &str,
        vector: Vector,
    ) -> Result<(), VectorDBError>;

    /// Insert multiple vectors into a collection.
    async fn insert_many(
        &mut self,
        collection: &str,
        vectors: Vec<Vector>,
    ) -> Result<(), VectorDBError>;

    /// Query for similar vectors.
    async fn query(
        &self,
        collection: &str,
        embedding: &[f32],
        top_k: usize,
    ) -> Result<Vec<QueryResult>, VectorDBError>;

    /// Delete a vector by ID.
    async fn delete(
        &mut self,
        collection: &str,
        id: &str,
    ) -> Result<(), VectorDBError>;

    /// Delete a collection.
    async fn delete_collection(&mut self, name: &str) -> Result<(), VectorDBError>;
}

/// In-memory vector database for testing and development.
pub struct InMemoryVectorDB {
    collections: HashMap<String, Vec<Vector>>,
}

impl InMemoryVectorDB {
    pub fn new() -> Self {
        Self {
            collections: HashMap::new(),
        }
    }

    fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() || a.is_empty() {
            return 0.0;
        }

        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if norm_a == 0.0 || norm_b == 0.0 {
            0.0
        } else {
            dot / (norm_a * norm_b)
        }
    }
}

impl Default for InMemoryVectorDB {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl VectorDB for InMemoryVectorDB {
    async fn create_collection(&mut self, name: &str) -> Result<(), VectorDBError> {
        self.collections
            .entry(name.to_string())
            .or_insert_with(Vec::new);
        Ok(())
    }

    async fn list_collections(&self) -> Result<Vec<String>, VectorDBError> {
        Ok(self.collections.keys().cloned().collect())
    }

    async fn insert(
        &mut self,
        collection: &str,
        vector: Vector,
    ) -> Result<(), VectorDBError> {
        let coll = self
            .collections
            .get_mut(collection)
            .ok_or_else(|| VectorDBError::CollectionNotFound(collection.to_string()))?;
        coll.push(vector);
        Ok(())
    }

    async fn insert_many(
        &mut self,
        collection: &str,
        vectors: Vec<Vector>,
    ) -> Result<(), VectorDBError> {
        let coll = self
            .collections
            .get_mut(collection)
            .ok_or_else(|| VectorDBError::CollectionNotFound(collection.to_string()))?;
        coll.extend(vectors);
        Ok(())
    }

    async fn query(
        &self,
        collection: &str,
        embedding: &[f32],
        top_k: usize,
    ) -> Result<Vec<QueryResult>, VectorDBError> {
        let coll = self
            .collections
            .get(collection)
            .ok_or_else(|| VectorDBError::CollectionNotFound(collection.to_string()))?;

        let mut results: Vec<QueryResult> = coll
            .iter()
            .map(|v| QueryResult {
                vector: v.clone(),
                score: Self::cosine_similarity(embedding, &v.embedding),
            })
            .collect();

        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(top_k);

        Ok(results)
    }

    async fn delete(
        &mut self,
        collection: &str,
        id: &str,
    ) -> Result<(), VectorDBError> {
        let coll = self
            .collections
            .get_mut(collection)
            .ok_or_else(|| VectorDBError::CollectionNotFound(collection.to_string()))?;

        let initial_len = coll.len();
        coll.retain(|v| v.id != id);

        if coll.len() == initial_len {
            return Err(VectorDBError::VectorNotFound(id.to_string()));
        }

        Ok(())
    }

    async fn delete_collection(&mut self, name: &str) -> Result<(), VectorDBError> {
        self.collections
            .remove(name)
            .ok_or_else(|| VectorDBError::CollectionNotFound(name.to_string()))?;
        Ok(())
    }
}

/// Stub for Qdrant vector database.
pub struct QdrantVectorDB;

impl QdrantVectorDB {
    pub fn new(_url: &str) -> Self {
        Self
    }
}

/// Stub for Pinecone vector database.
pub struct PineconeVectorDB;

impl PineconeVectorDB {
    pub fn new(_api_key: &str, _environment: &str) -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_and_list_collections() {
        let mut db = InMemoryVectorDB::new();
        db.create_collection("test").await.unwrap();
        let collections = db.list_collections().await.unwrap();
        assert!(collections.contains(&"test".to_string()));
    }

    #[tokio::test]
    async fn test_insert_and_query() {
        let mut db = InMemoryVectorDB::new();
        db.create_collection("test").await.unwrap();

        let v1 = Vector {
            id: "1".to_string(),
            embedding: vec![1.0, 0.0, 0.0],
            metadata: serde_json::json!({}),
        };
        let v2 = Vector {
            id: "2".to_string(),
            embedding: vec![0.0, 1.0, 0.0],
            metadata: serde_json::json!({}),
        };

        db.insert("test", v1).await.unwrap();
        db.insert("test", v2).await.unwrap();

        let results = db.query("test", &[1.0, 0.0, 0.0], 2).await.unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].vector.id, "1");
        assert!(results[0].score > 0.99);
    }

    #[tokio::test]
    async fn test_delete_vector() {
        let mut db = InMemoryVectorDB::new();
        db.create_collection("test").await.unwrap();

        let v = Vector {
            id: "1".to_string(),
            embedding: vec![1.0, 0.0],
            metadata: serde_json::json!({}),
        };
        db.insert("test", v).await.unwrap();
        db.delete("test", "1").await.unwrap();

        let results = db.query("test", &[1.0, 0.0], 10).await.unwrap();
        assert!(results.is_empty());
    }
}
