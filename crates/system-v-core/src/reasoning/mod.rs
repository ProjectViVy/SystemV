//! Reasoning module for chain-of-thought and structured reasoning.

use serde::{Deserialize, Serialize};

/// A reasoning step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningStep {
    pub thought: String,
    pub action: Option<String>,
    pub observation: Option<String>,
}

/// A chain of reasoning steps.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningChain {
    pub steps: Vec<ReasoningStep>,
    pub conclusion: Option<String>,
}

impl ReasoningChain {
    pub fn new() -> Self {
        Self {
            steps: Vec::new(),
            conclusion: None,
        }
    }

    /// Add a thought step.
    pub fn think(&mut self, thought: &str) {
        self.steps.push(ReasoningStep {
            thought: thought.to_string(),
            action: None,
            observation: None,
        });
    }

    /// Add an action step.
    pub fn act(&mut self, thought: &str, action: &str) {
        self.steps.push(ReasoningStep {
            thought: thought.to_string(),
            action: Some(action.to_string()),
            observation: None,
        });
    }

    /// Add an observation to the last step.
    pub fn observe(&mut self, observation: &str) {
        if let Some(last) = self.steps.last_mut() {
            last.observation = Some(observation.to_string());
        }
    }

    /// Set the conclusion.
    pub fn conclude(&mut self, conclusion: &str) {
        self.conclusion = Some(conclusion.to_string());
    }

    /// Get the reasoning as a formatted string.
    pub fn format(&self) -> String {
        let mut output = String::new();
        for (i, step) in self.steps.iter().enumerate() {
            output.push_str(&format!("Step {}: {}\n", i + 1, step.thought));
            if let Some(action) = &step.action {
                output.push_str(&format!("  Action: {}\n", action));
            }
            if let Some(observation) = &step.observation {
                output.push_str(&format!("  Observation: {}\n", observation));
            }
        }
        if let Some(conclusion) = &self.conclusion {
            output.push_str(&format!("\nConclusion: {}\n", conclusion));
        }
        output
    }
}

impl Default for ReasoningChain {
    fn default() -> Self {
        Self::new()
    }
}

/// Prompt template for chain-of-thought reasoning.
pub struct ChainOfThoughtPrompt {
    pub prefix: String,
    pub suffix: String,
}

impl ChainOfThoughtPrompt {
    pub fn new(prefix: &str, suffix: &str) -> Self {
        Self {
            prefix: prefix.to_string(),
            suffix: suffix.to_string(),
        }
    }

    /// Generate a prompt with chain-of-thought instructions.
    pub fn generate(&self, question: &str) -> String {
        format!(
            "{}\n\nQuestion: {}\n\nLet me think step by step:\n1.",
            self.prefix, question
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reasoning_chain() {
        let mut chain = ReasoningChain::new();
        chain.think("I need to understand the problem");
        chain.act("Analyze the input", "Parse the data");
        chain.observe("The data shows a pattern");

        assert_eq!(chain.steps.len(), 2); // think and act are separate steps, observe modifies the last one
        assert!(chain.conclusion.is_none());

        chain.conclude("The answer is 42");
        assert!(chain.conclusion.is_some());

        let formatted = chain.format();
        assert!(formatted.contains("Step 1"));
        assert!(formatted.contains("Conclusion"));
    }

    #[test]
    fn test_chain_of_thought_prompt() {
        let prompt = ChainOfThoughtPrompt::new(
            "You are a helpful assistant.",
            "Please provide your answer.",
        );

        let generated = prompt.generate("What is 2+2?");
        assert!(generated.contains("What is 2+2?"));
        assert!(generated.contains("step by step"));
    }
}
