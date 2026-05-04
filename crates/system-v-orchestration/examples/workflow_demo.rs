//! Workflow orchestration demonstration.

use system_v_orchestration::workflow::{Workflow, Step, StepType, StepResult, StepStatus};

fn main() {
    println!("=== Workflow Demo ===\n");

    let mut workflow = Workflow::new("data-pipeline");

    // Add steps with dependencies
    workflow.add_step(Step {
        id: "fetch".to_string(),
        name: "Fetch data from API".to_string(),
        step_type: StepType::Action,
        dependencies: vec![],
    });

    workflow.add_step(Step {
        id: "parse".to_string(),
        name: "Parse JSON response".to_string(),
        step_type: StepType::Action,
        dependencies: vec!["fetch".to_string()],
    });

    workflow.add_step(Step {
        id: "analyze".to_string(),
        name: "Run analysis".to_string(),
        step_type: StepType::Action,
        dependencies: vec!["parse".to_string()],
    });

    workflow.add_step(Step {
        id: "report".to_string(),
        name: "Generate report".to_string(),
        step_type: StepType::Action,
        dependencies: vec!["analyze".to_string()],
    });

    // Calculate execution order
    workflow.calculate_execution_order().unwrap();
    println!("Execution order: {:?}", workflow.execution_order());

    // Simulate execution
    let order: Vec<String> = workflow.execution_order().to_vec();
    for step_id in &order {
        println!("Executing: {}", step_id);
        workflow.record_result(StepResult {
            step_id: step_id.clone(),
            status: StepStatus::Completed,
            output: serde_json::json!({"result": format!("{} completed", step_id)}),
        });
    }

    println!("\nWorkflow complete: {}", workflow.is_complete());
    println!("\n=== Demo Complete ===");
}
