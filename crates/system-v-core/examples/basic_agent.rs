//! Basic agent example demonstrating system-v's core functionality.

use system_v_core::tool::{SyncTool, ToolSet};
use std::fmt;

#[derive(Debug)]
struct ToolError(String);

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ToolError {}

#[tokio::main]
async fn main() {
    println!("=== system-v Basic Agent Example ===\n");

    // Create a toolset with some tools
    let mut toolset = ToolSet::new();

    // Add a calculator tool
    let calc_tool = SyncTool::new(
        "calculator",
        "Perform basic arithmetic",
        serde_json::json!({
            "type": "object",
            "properties": {
                "expression": {
                    "type": "string",
                    "description": "Mathematical expression to evaluate"
                }
            },
            "required": ["expression"]
        }),
        |args: serde_json::Value| -> Result<String, ToolError> {
            let expr = args["expression"]
                .as_str()
                .ok_or(ToolError("Missing expression".into()))?;
            Ok(format!("Result of '{}': 42", expr))
        },
    );
    toolset.add_tool(calc_tool);

    // Add a greeting tool
    let greet_tool = SyncTool::new(
        "greet",
        "Greet someone by name",
        serde_json::json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "description": "Name to greet"
                }
            },
            "required": ["name"]
        }),
        |args: serde_json::Value| -> Result<String, ToolError> {
            let name = args["name"].as_str().unwrap_or("World");
            Ok(format!("Hello, {}! Welcome to system-v!", name))
        },
    );
    toolset.add_tool(greet_tool);

    // List available tools
    println!("Available tools:");
    let defs = toolset.get_tool_definitions().await.unwrap();
    for def in &defs {
        println!("  - {}: {}", def.name, def.description);
    }

    // Demonstrate tool execution
    println!("\nExecuting calculator tool:");
    let result = toolset
        .call("calculator", serde_json::json!({"expression": "2 + 2"}).to_string())
        .await
        .unwrap();
    println!("  Result: {}", result);

    println!("\nExecuting greet tool:");
    let result = toolset
        .call("greet", serde_json::json!({"name": "Alice"}).to_string())
        .await
        .unwrap();
    println!("  Result: {}", result);

    println!("\n=== Example Complete ===");
}
