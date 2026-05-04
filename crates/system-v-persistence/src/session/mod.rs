//! Session persistence for conversation history.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Role of a message sender.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Role {
    User,
    Assistant,
    System,
}

/// A message in a conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// A conversation session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub session_id: String,
    pub user_id: String,
    pub metadata: serde_json::Value,
    pub messages: Vec<Message>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Session {
    pub fn new(session_id: &str, user_id: &str) -> Self {
        let now = chrono::Utc::now();
        Self {
            session_id: session_id.to_string(),
            user_id: user_id.to_string(),
            metadata: serde_json::json!({}),
            messages: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Add a message to the session.
    pub fn add_message(&mut self, role: Role, content: &str) {
        self.messages.push(Message {
            role,
            content: content.to_string(),
            timestamp: chrono::Utc::now(),
        });
        self.updated_at = chrono::Utc::now();
    }
}

/// Trait for session storage backends.
pub trait SessionStore: Send + Sync {
    /// Save a session.
    fn save(&mut self, session: &Session) -> Result<(), String>;

    /// Load a session by ID.
    fn load(&self, session_id: &str) -> Result<Option<Session>, String>;

    /// Delete a session.
    fn delete(&mut self, session_id: &str) -> Result<(), String>;

    /// List all sessions for a user.
    fn list_sessions(&self, user_id: &str) -> Result<Vec<Session>, String>;
}

/// In-memory session store for testing.
pub struct InMemorySessionStore {
    sessions: HashMap<String, Session>,
}

impl InMemorySessionStore {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }
}

impl Default for InMemorySessionStore {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionStore for InMemorySessionStore {
    fn save(&mut self, session: &Session) -> Result<(), String> {
        self.sessions
            .insert(session.session_id.clone(), session.clone());
        Ok(())
    }

    fn load(&self, session_id: &str) -> Result<Option<Session>, String> {
        Ok(self.sessions.get(session_id).cloned())
    }

    fn delete(&mut self, session_id: &str) -> Result<(), String> {
        self.sessions.remove(session_id);
        Ok(())
    }

    fn list_sessions(&self, user_id: &str) -> Result<Vec<Session>, String> {
        Ok(self
            .sessions
            .values()
            .filter(|s| s.user_id == user_id)
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_add_message() {
        let mut session = Session::new("s1", "u1");
        session.add_message(Role::User, "Hello");
        session.add_message(Role::Assistant, "Hi there!");
        assert_eq!(session.messages.len(), 2);
    }

    #[test]
    fn test_in_memory_store() {
        let mut store = InMemorySessionStore::new();
        let mut session = Session::new("s1", "u1");
        session.add_message(Role::User, "Test");

        store.save(&session).unwrap();
        let loaded = store.load("s1").unwrap().unwrap();
        assert_eq!(loaded.session_id, "s1");
        assert_eq!(loaded.messages.len(), 1);

        let sessions = store.list_sessions("u1").unwrap();
        assert_eq!(sessions.len(), 1);

        store.delete("s1").unwrap();
        assert!(store.load("s1").unwrap().is_none());
    }
}
