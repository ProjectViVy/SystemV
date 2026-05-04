//! Workflow engine for DAG-based execution.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A step in a workflow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    pub name: String,
    pub step_type: StepType,
    pub dependencies: Vec<String>,
}

/// Type of workflow step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepType {
    /// Execute a single action.
    Action,
    /// Execute multiple steps in sequence.
    Steps(Vec<String>),
    /// Execute multiple steps in parallel.
    Parallel(Vec<String>),
    /// Loop until condition is met.
    Loop {
        body: String,
        max_iterations: usize,
    },
    /// Conditional execution.
    Condition {
        condition: String,
        then_step: String,
        else_step: Option<String>,
    },
    /// Route to different steps based on input.
    Router {
        routes: HashMap<String, String>,
    },
}

/// Status of a workflow step.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StepStatus {
    Pending,
    Running,
    Completed,
    Failed(String),
    Skipped,
}

/// Result of executing a step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_id: String,
    pub status: StepStatus,
    pub output: serde_json::Value,
}

/// Workflow execution engine.
pub struct Workflow {
    pub name: String,
    steps: HashMap<String, Step>,
    execution_order: Vec<String>,
    results: HashMap<String, StepResult>,
}

impl Workflow {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            steps: HashMap::new(),
            execution_order: Vec::new(),
            results: HashMap::new(),
        }
    }

    /// Add a step to the workflow.
    pub fn add_step(&mut self, step: Step) {
        self.steps.insert(step.id.clone(), step);
    }

    /// Get a step by ID.
    pub fn get_step(&self, id: &str) -> Option<&Step> {
        self.steps.get(id)
    }

    /// Get all step IDs.
    pub fn step_ids(&self) -> Vec<&str> {
        self.steps.keys().map(|s| s.as_str()).collect()
    }

    /// Calculate execution order based on dependencies (topological sort).
    pub fn calculate_execution_order(&mut self) -> Result<(), String> {
        let mut visited = std::collections::HashSet::new();
        let mut order = Vec::new();

        for step_id in self.steps.keys() {
            if !visited.contains(step_id) {
                self.visit(step_id, &mut visited, &mut order)?;
            }
        }

        self.execution_order = order;
        Ok(())
    }

    fn visit(
        &self,
        step_id: &str,
        visited: &mut std::collections::HashSet<String>,
        order: &mut Vec<String>,
    ) -> Result<(), String> {
        if visited.contains(step_id) {
            return Ok(());
        }

        let step = self
            .steps
            .get(step_id)
            .ok_or_else(|| format!("Step '{}' not found", step_id))?;

        for dep in &step.dependencies {
            if !visited.contains(dep) {
                self.visit(dep, visited, order)?;
            }
        }

        visited.insert(step_id.to_string());
        order.push(step_id.to_string());
        Ok(())
    }

    /// Get execution order.
    pub fn execution_order(&self) -> &[String] {
        &self.execution_order
    }

    /// Record a step result.
    pub fn record_result(&mut self, result: StepResult) {
        self.results.insert(result.step_id.clone(), result);
    }

    /// Get a step result.
    pub fn get_result(&self, step_id: &str) -> Option<&StepResult> {
        self.results.get(step_id)
    }

    /// Get all results.
    pub fn results(&self) -> &HashMap<String, StepResult> {
        &self.results
    }

    /// Check if workflow is complete (all steps have results).
    pub fn is_complete(&self) -> bool {
        self.steps.keys().all(|id| self.results.contains_key(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_creation() {
        let wf = Workflow::new("test-workflow");
        assert_eq!(wf.name, "test-workflow");
        assert!(wf.step_ids().is_empty());
    }

    #[test]
    fn test_add_step() {
        let mut wf = Workflow::new("test");
        wf.add_step(Step {
            id: "s1".to_string(),
            name: "Step 1".to_string(),
            step_type: StepType::Action,
            dependencies: vec![],
        });
        assert_eq!(wf.step_ids().len(), 1);
    }

    #[test]
    fn test_execution_order() {
        let mut wf = Workflow::new("test");
        wf.add_step(Step {
            id: "s1".to_string(),
            name: "Step 1".to_string(),
            step_type: StepType::Action,
            dependencies: vec![],
        });
        wf.add_step(Step {
            id: "s2".to_string(),
            name: "Step 2".to_string(),
            step_type: StepType::Action,
            dependencies: vec!["s1".to_string()],
        });
        wf.add_step(Step {
            id: "s3".to_string(),
            name: "Step 3".to_string(),
            step_type: StepType::Action,
            dependencies: vec!["s2".to_string()],
        });

        wf.calculate_execution_order().unwrap();
        let order = wf.execution_order();

        // s1 must come before s2, s2 before s3
        let pos_s1 = order.iter().position(|x| x == "s1").unwrap();
        let pos_s2 = order.iter().position(|x| x == "s2").unwrap();
        let pos_s3 = order.iter().position(|x| x == "s3").unwrap();

        assert!(pos_s1 < pos_s2);
        assert!(pos_s2 < pos_s3);
    }

    #[test]
    fn test_workflow_completion() {
        let mut wf = Workflow::new("test");
        wf.add_step(Step {
            id: "s1".to_string(),
            name: "Step 1".to_string(),
            step_type: StepType::Action,
            dependencies: vec![],
        });

        assert!(!wf.is_complete());

        wf.record_result(StepResult {
            step_id: "s1".to_string(),
            status: StepStatus::Completed,
            output: serde_json::json!({}),
        });

        assert!(wf.is_complete());
    }

    #[test]
    fn test_parallel_steps() {
        let mut wf = Workflow::new("test");
        wf.add_step(Step {
            id: "s1".to_string(),
            name: "Step 1".to_string(),
            step_type: StepType::Action,
            dependencies: vec![],
        });
        wf.add_step(Step {
            id: "s2".to_string(),
            name: "Step 2".to_string(),
            step_type: StepType::Action,
            dependencies: vec![],
        });
        wf.add_step(Step {
            id: "s3".to_string(),
            name: "Parallel".to_string(),
            step_type: StepType::Parallel(vec!["s1".to_string(), "s2".to_string()]),
            dependencies: vec!["s1".to_string(), "s2".to_string()],
        });

        wf.calculate_execution_order().unwrap();
        let order = wf.execution_order();
        assert_eq!(order.len(), 3);
    }
}
