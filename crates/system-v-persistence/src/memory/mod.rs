//! Memory management for user memories and conversation context.

use serde::{Deserialize, Serialize};

/// Type of memory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MemoryType {
    /// Factual information about the user.
    Fact,
    /// User preferences (style, tone, etc.).
    Preference,
    /// Contextual information (current project, goals, etc.).
    Context,
}

/// A stored memory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub user_id: String,
    pub content: String,
    pub memory_type: MemoryType,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Memory manager for storing and retrieving user memories.
pub struct MemoryManager {
    memories: Vec<Memory>,
}

impl MemoryManager {
    pub fn new() -> Self {
        Self {
            memories: Vec::new(),
        }
    }

    /// Add a new memory.
    pub fn add_memory(
        &mut self,
        user_id: &str,
        content: &str,
        memory_type: MemoryType,
    ) -> Memory {
        let memory = Memory {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            content: content.to_string(),
            memory_type,
            created_at: chrono::Utc::now(),
        };
        self.memories.push(memory.clone());
        memory
    }

    /// Get all memories for a user.
    pub fn get_memories(&self, user_id: &str) -> Vec<&Memory> {
        self.memories
            .iter()
            .filter(|m| m.user_id == user_id)
            .collect()
    }

    /// Search memories by content (simple substring match).
    pub fn search_memories(&self, user_id: &str, query: &str) -> Vec<&Memory> {
        let query_lower = query.to_lowercase();
        self.memories
            .iter()
            .filter(|m| {
                m.user_id == user_id && m.content.to_lowercase().contains(&query_lower)
            })
            .collect()
    }

    /// Delete a memory by ID.
    pub fn delete_memory(&mut self, id: &str) -> bool {
        let initial_len = self.memories.len();
        self.memories.retain(|m| m.id != id);
        self.memories.len() < initial_len
    }

    /// Get memory count for a user.
    pub fn count(&self, user_id: &str) -> usize {
        self.memories.iter().filter(|m| m.user_id == user_id).count()
    }
}

impl Default for MemoryManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_memories() {
        let mut mgr = MemoryManager::new();
        mgr.add_memory("user1", "Likes Rust", MemoryType::Preference);
        mgr.add_memory("user1", "Works on AI", MemoryType::Fact);
        mgr.add_memory("user2", "Different user", MemoryType::Fact);

        let memories = mgr.get_memories("user1");
        assert_eq!(memories.len(), 2);
    }

    #[test]
    fn test_search_memories() {
        let mut mgr = MemoryManager::new();
        mgr.add_memory("user1", "Likes Rust programming", MemoryType::Preference);
        mgr.add_memory("user1", "Works on Python", MemoryType::Fact);

        let results = mgr.search_memories("user1", "rust");
        assert_eq!(results.len(), 1);
        assert!(results[0].content.contains("Rust"));
    }

    #[test]
    fn test_delete_memory() {
        let mut mgr = MemoryManager::new();
        let mem = mgr.add_memory("user1", "Test", MemoryType::Fact);
        assert!(mgr.delete_memory(&mem.id));
        assert_eq!(mgr.count("user1"), 0);
    }
}
