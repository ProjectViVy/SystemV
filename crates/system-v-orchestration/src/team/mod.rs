//! Team orchestration for coordinating multiple agents.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

/// Team execution mode.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TeamMode {
    /// Single primary agent with supporting agents.
    Coordinate,
    /// Route requests to specialized agents.
    Route,
    /// Broadcast to all agents.
    Broadcast,
    /// Task-based with dependencies.
    Tasks,
}

/// A message between agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMessage {
    pub from: String,
    pub to: String,
    pub content: String,
    pub message_type: MessageType,
}

/// Type of agent message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    Task,
    Response,
    Error,
    Status,
}

/// Status of an agent in the team.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentStatus {
    Idle,
    Working,
    Completed,
    Failed(String),
}

/// An agent in the team.
pub struct TeamAgent {
    pub name: String,
    pub status: AgentStatus,
    pub sender: mpsc::Sender<AgentMessage>,
    pub receiver: Arc<Mutex<mpsc::Receiver<AgentMessage>>>,
}

impl TeamAgent {
    pub fn new(name: &str) -> Self {
        let (tx, rx) = mpsc::channel(100);
        Self {
            name: name.to_string(),
            status: AgentStatus::Idle,
            sender: tx,
            receiver: Arc::new(Mutex::new(rx)),
        }
    }

    /// Send a message to this agent.
    pub async fn send(&self, message: AgentMessage) -> Result<(), String> {
        self.sender
            .send(message)
            .await
            .map_err(|e| e.to_string())
    }
}

/// Team for orchestrating multiple agents.
pub struct Team {
    pub name: String,
    pub mode: TeamMode,
    agents: HashMap<String, TeamAgent>,
    message_log: Vec<AgentMessage>,
}

impl Team {
    pub fn new(name: &str, mode: TeamMode) -> Self {
        Self {
            name: name.to_string(),
            mode,
            agents: HashMap::new(),
            message_log: Vec::new(),
        }
    }

    /// Add an agent to the team.
    pub fn add_agent(&mut self, agent: TeamAgent) {
        self.agents.insert(agent.name.clone(), agent);
    }

    /// Get an agent by name.
    pub fn get_agent(&self, name: &str) -> Option<&TeamAgent> {
        self.agents.get(name)
    }

    /// Get all agent names.
    pub fn agent_names(&self) -> Vec<&str> {
        self.agents.keys().map(|s| s.as_str()).collect()
    }

    /// Send a message between agents.
    pub async fn send_message(&mut self, message: AgentMessage) -> Result<(), String> {
        let to = message.to.clone();
        self.message_log.push(message.clone());

        if let Some(agent) = self.agents.get(&to) {
            agent.send(message).await
        } else {
            Err(format!("Agent '{}' not found", to))
        }
    }

    /// Broadcast a message to all agents.
    pub async fn broadcast(&mut self, from: &str, content: &str) -> Result<(), String> {
        let agent_names: Vec<String> = self.agents.keys().cloned().collect();
        for to in agent_names {
            if to != from {
                let message = AgentMessage {
                    from: from.to_string(),
                    to,
                    content: content.to_string(),
                    message_type: MessageType::Status,
                };
                self.send_message(message).await?;
            }
        }
        Ok(())
    }

    /// Get message log.
    pub fn message_log(&self) -> &[AgentMessage] {
        &self.message_log
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_team_creation() {
        let team = Team::new("test-team", TeamMode::Coordinate);
        assert_eq!(team.name, "test-team");
        assert!(team.agent_names().is_empty());
    }

    #[tokio::test]
    async fn test_add_agent() {
        let mut team = Team::new("test-team", TeamMode::Coordinate);
        let agent = TeamAgent::new("worker-1");
        team.add_agent(agent);
        assert_eq!(team.agent_names().len(), 1);
        assert!(team.get_agent("worker-1").is_some());
    }

    #[tokio::test]
    async fn test_send_message() {
        let mut team = Team::new("test-team", TeamMode::Coordinate);
        let agent = TeamAgent::new("worker-1");
        team.add_agent(agent);

        let msg = AgentMessage {
            from: "lead".to_string(),
            to: "worker-1".to_string(),
            content: "Hello".to_string(),
            message_type: MessageType::Task,
        };

        team.send_message(msg).await.unwrap();
        assert_eq!(team.message_log().len(), 1);
    }

    #[tokio::test]
    async fn test_broadcast() {
        let mut team = Team::new("test-team", TeamMode::Broadcast);
        team.add_agent(TeamAgent::new("worker-1"));
        team.add_agent(TeamAgent::new("worker-2"));

        team.broadcast("lead", "Hello all").await.unwrap();
        assert_eq!(team.message_log().len(), 2);
    }
}
