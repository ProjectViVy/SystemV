//! Tool system demonstration.

use system_v_core::tool::{SyncTool, Tool, ToolSet};
use serde::Deserialize;
use std::fmt;

#[derive(Debug)]
struct ToolError(String);

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ToolError {}

// Define a custom tool using the Tool trait
#[derive(Deserialize)]
struct ReverseArgs {
    text: String,
}

struct ReverseTool;

impl Tool for ReverseTool {
    const NAME: &'static str = "reverse";
    type Error = ToolError;
    type Args = ReverseArgs;
    type Output = String;

    fn definition<'a>(&'a self, _prompt: String) -> system_v_core::tool::BoxFuture<'a, system_v_core::tool::ToolDefinition> {
        Box::pin(async move {
            system_v_core::tool::ToolDefinition {
                name: Self::NAME.to_string(),
                description: "Reverse a string".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "text": { "type": "string" }
                    },
                    "required": ["text"]
                }),
            }
        })
    }

    fn call(&self, args: ReverseArgs) -> system_v_core::tool::BoxFuture<'_, Result<String, ToolError>> {
        Box::pin(async move {
            Ok(args.text.chars().rev().collect())
        })
    }
}

#[tokio::main]
async fn main() {
    println!("=== Tool System Demo ===\n");

    let mut toolset = ToolSet::new();

    // Add a SyncTool
    let echo = SyncTool::new(
        "echo",
        "Echo the input",
        serde_json::json!({
            "type": "object",
            "properties": { "text": { "type": "string" } },
            "required": ["text"]
        }),
        |args: serde_json::Value| -> Result<String, ToolError> {
            Ok(args["text"].as_str().unwrap_or("").to_string())
        },
    );
    toolset.add_tool(echo);

    // Add a Tool trait implementation
    toolset.add_tool(ReverseTool);

    // List tools
    println!("Available tools:");
    let defs = toolset.get_tool_definitions().await.unwrap();
    for def in &defs {
        println!("  - {}: {}", def.name, def.description);
    }

    // Use the tools
    println!("\nEcho tool:");
    let result = toolset.call("echo", serde_json::json!({"text": "Hello!"}).to_string()).await.unwrap();
    println!("  {}", result);

    println!("\nReverse tool:");
    let result = toolset.call("reverse", serde_json::json!({"text": "Hello!"}).to_string()).await.unwrap();
    println!("  {}", result);

    println!("\n=== Demo Complete ===");
}
