//! Tests for the Tool abstraction: Tool trait, ToolDyn, ToolSet, and SyncTool.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use system_v_core::tool::{BoxFuture, SyncTool, Tool, ToolDefinition, ToolDyn, ToolError, ToolSet, ToolSetError};

// ---------------------------------------------------------------------------
// Mock tools
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct AddArgs {
    x: i32,
    y: i32,
}

#[derive(Debug, thiserror::Error)]
#[error("Math error")]
struct MathError;

struct Adder;

impl Tool for Adder {
    const NAME: &'static str = "add";
    type Error = MathError;
    type Args = AddArgs;
    type Output = i32;

    fn definition<'a>(&'a self, _prompt: String) -> BoxFuture<'a, ToolDefinition> {
        Box::pin(async {
            ToolDefinition {
                name: "add".to_string(),
                description: "Add x and y together".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "x": { "type": "number", "description": "First number" },
                        "y": { "type": "number", "description": "Second number" }
                    },
                    "required": ["x", "y"]
                }),
            }
        })
    }

    fn call<'a>(&'a self, args: AddArgs) -> BoxFuture<'a, Result<i32, MathError>> {
        Box::pin(async move { Ok(args.x + args.y) })
    }
}

#[derive(Deserialize)]
struct SubtractArgs {
    x: i32,
    y: i32,
}

struct Subtracter;

impl Tool for Subtracter {
    const NAME: &'static str = "subtract";
    type Error = MathError;
    type Args = SubtractArgs;
    type Output = i32;

    fn definition<'a>(&'a self, _prompt: String) -> BoxFuture<'a, ToolDefinition> {
        Box::pin(async {
            ToolDefinition {
                name: "subtract".to_string(),
                description: "Subtract y from x".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "x": { "type": "number" },
                        "y": { "type": "number" }
                    },
                    "required": ["x", "y"]
                }),
            }
        })
    }

    fn call<'a>(
        &'a self,
        args: SubtractArgs,
    ) -> BoxFuture<'a, Result<i32, MathError>> {
        Box::pin(async move { Ok(args.x - args.y) })
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Greeting error")]
struct GreetingError;

#[derive(Deserialize)]
struct GreetArgs {
    name: String,
}

#[derive(Serialize)]
struct GreetOutput {
    greeting: String,
}

struct Greeter;

impl Tool for Greeter {
    const NAME: &'static str = "greet";
    type Error = GreetingError;
    type Args = GreetArgs;
    type Output = GreetOutput;

    fn definition<'a>(&'a self, _prompt: String) -> BoxFuture<'a, ToolDefinition> {
        Box::pin(async {
            ToolDefinition {
                name: "greet".to_string(),
                description: "Greet someone by name".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" }
                    },
                    "required": ["name"]
                }),
            }
        })
    }

    fn call<'a>(
        &'a self,
        args: GreetArgs,
    ) -> BoxFuture<'a, Result<GreetOutput, GreetingError>> {
        Box::pin(async move {
            Ok(GreetOutput {
                greeting: format!("Hello, {}!", args.name),
            })
        })
    }
}

// A tool that always fails
struct FailingTool;

impl Tool for FailingTool {
    const NAME: &'static str = "fail";
    type Error = MathError;
    type Args = serde_json::Value;
    type Output = String;

    fn definition<'a>(&'a self, _prompt: String) -> BoxFuture<'a, ToolDefinition> {
        Box::pin(async {
            ToolDefinition {
                name: "fail".to_string(),
                description: "Always fails".to_string(),
                parameters: serde_json::json!({"type": "object"}),
            }
        })
    }

    fn call<'a>(
        &'a self,
        _args: serde_json::Value,
    ) -> BoxFuture<'a, Result<String, MathError>> {
        Box::pin(async { Err(MathError) })
    }
}

// ---------------------------------------------------------------------------
// Tests: Tool trait
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_tool_name() {
    let adder = Adder;
    assert_eq!(Tool::name(&adder), "add");
}

#[tokio::test]
async fn test_tool_definition() {
    let adder = Adder;
    let def = Tool::definition(&adder, String::new()).await;
    assert_eq!(def.name, "add");
    assert_eq!(def.description, "Add x and y together");
    assert!(def.parameters.is_object());
}

#[tokio::test]
async fn test_tool_call() {
    let adder = Adder;
    let result = Tool::call(&adder, AddArgs { x: 3, y: 4 }).await.unwrap();
    assert_eq!(result, 7);
}

// ---------------------------------------------------------------------------
// Tests: ToolDyn (object safety + dynamic dispatch)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_tool_dyn_is_object_safe() {
    // This compiles iff ToolDyn is object-safe.
    let tools: Vec<Box<dyn ToolDyn>> = vec![
        Box::new(Adder),
        Box::new(Subtracter),
        Box::new(Greeter),
    ];
    assert_eq!(tools.len(), 3);
}

#[tokio::test]
async fn test_tool_dyn_name() {
    let tool: Box<dyn ToolDyn> = Box::new(Adder);
    assert_eq!(tool.name(), "add");
}

#[tokio::test]
async fn test_tool_dyn_call() {
    let tool: Box<dyn ToolDyn> = Box::new(Adder);
    let result = tool
        .call(r#"{"x": 10, "y": 20}"#.to_string())
        .await
        .unwrap();
    // i32 serializes as a JSON number, which becomes a string via to_string()
    assert_eq!(result, "30");
}

#[tokio::test]
async fn test_tool_dyn_object_output() {
    let tool: Box<dyn ToolDyn> = Box::new(Greeter);
    let result = tool
        .call(r#"{"name": "Alice"}"#.to_string())
        .await
        .unwrap();
    // GreetOutput is serialized as JSON
    let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
    assert_eq!(parsed["greeting"], "Hello, Alice!");
}

#[tokio::test]
async fn test_tool_dyn_string_output_preserved() {
    // A tool that returns a String should get the string verbatim.
    struct StringTool;
    impl Tool for StringTool {
        const NAME: &'static str = "stringy";
        type Error = MathError;
        type Args = serde_json::Value;
        type Output = String;

        fn definition<'a>(&'a self, _prompt: String) -> BoxFuture<'a, ToolDefinition> {
            Box::pin(async {
                ToolDefinition {
                    name: "stringy".to_string(),
                    description: "Returns a string".to_string(),
                    parameters: serde_json::json!({"type": "object"}),
                }
            })
        }

        fn call<'a>(
            &'a self,
            _args: serde_json::Value,
        ) -> BoxFuture<'a, Result<String, MathError>> {
            Box::pin(async { Ok("Hello\nWorld".to_string()) })
        }
    }

    let tool: Box<dyn ToolDyn> = Box::new(StringTool);
    let result = tool.call("{}".to_string()).await.unwrap();
    assert_eq!(result, "Hello\nWorld");
}

#[tokio::test]
async fn test_tool_dyn_invalid_json_args() {
    let tool: Box<dyn ToolDyn> = Box::new(Adder);
    let result = tool.call("not json".to_string()).await;
    assert!(result.is_err());
    match result.unwrap_err() {
        ToolError::JsonError(_) => {}
        other => panic!("Expected JsonError, got: {other:?}"),
    }
}

#[tokio::test]
async fn test_tool_dyn_tool_error_propagation() {
    let tool: Box<dyn ToolDyn> = Box::new(FailingTool);
    let result = tool.call("{}".to_string()).await;
    assert!(result.is_err());
    match result.unwrap_err() {
        ToolError::ToolCallError(e) => {
            assert!(e.to_string().contains("Math error"));
        }
        other => panic!("Expected ToolCallError, got: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Tests: ToolDyn stored in a struct (agent-like usage)
// ---------------------------------------------------------------------------

struct AgentLike {
    tools: Vec<Arc<dyn ToolDyn>>,
    instructions: Vec<String>,
}

#[tokio::test]
async fn test_tool_dyn_in_struct() {
    let agent = AgentLike {
        tools: vec![Arc::new(Adder), Arc::new(Greeter)],
        instructions: vec!["You are helpful.".to_string()],
    };

    assert_eq!(agent.tools.len(), 2);
    assert_eq!(agent.tools[0].name(), "add");
    assert_eq!(agent.tools[1].name(), "greet");

    let result = agent.tools[0]
        .call(r#"{"x": 1, "y": 2}"#.to_string())
        .await
        .unwrap();
    assert_eq!(result, "3");
}

// ---------------------------------------------------------------------------
// Tests: ToolSet
// ---------------------------------------------------------------------------

fn make_toolset() -> ToolSet {
    let mut ts = ToolSet::new();
    ts.add_tool(Adder);
    ts.add_tool(Subtracter);
    ts
}

#[tokio::test]
async fn test_toolset_contains() {
    let ts = make_toolset();
    assert!(ts.contains("add"));
    assert!(ts.contains("subtract"));
    assert!(!ts.contains("multiply"));
}

#[tokio::test]
async fn test_toolset_len() {
    let ts = make_toolset();
    assert_eq!(ts.len(), 2);
    assert!(!ts.is_empty());
}

#[tokio::test]
async fn test_toolset_is_empty() {
    let ts = ToolSet::new();
    assert!(ts.is_empty());
}

#[tokio::test]
async fn test_toolset_get_tool_definitions() {
    let ts = make_toolset();
    let defs = ts.get_tool_definitions().await.unwrap();
    assert_eq!(defs.len(), 2);
    let names: Vec<&str> = defs.iter().map(|d| d.name.as_str()).collect();
    assert!(names.contains(&"add"));
    assert!(names.contains(&"subtract"));
}

#[tokio::test]
async fn test_toolset_call() {
    let ts = make_toolset();
    let result = ts
        .call("add", r#"{"x": 5, "y": 7}"#.to_string())
        .await
        .unwrap();
    assert_eq!(result, "12");
}

#[tokio::test]
async fn test_toolset_call_not_found() {
    let ts = make_toolset();
    let result = ts.call("multiply", "{}".to_string()).await;
    match result.unwrap_err() {
        ToolSetError::ToolNotFoundError(name) => assert_eq!(name, "multiply"),
        other => panic!("Expected ToolNotFoundError, got: {other:?}"),
    }
}

#[tokio::test]
async fn test_toolset_delete_tool() {
    let mut ts = make_toolset();
    assert_eq!(ts.len(), 2);
    ts.delete_tool("add");
    assert!(!ts.contains("add"));
    assert_eq!(ts.len(), 1);
}

#[tokio::test]
async fn test_toolset_delete_missing_tool() {
    let mut ts = make_toolset();
    ts.delete_tool("nonexistent");
    assert_eq!(ts.len(), 2);
}

#[tokio::test]
async fn test_toolset_add_tools_merge() {
    let mut ts1 = ToolSet::new();
    ts1.add_tool(Adder);

    let mut ts2 = ToolSet::new();
    ts2.add_tool(Subtracter);

    ts1.add_tools(ts2);
    assert_eq!(ts1.len(), 2);
    assert!(ts1.contains("add"));
    assert!(ts1.contains("subtract"));
}

#[tokio::test]
async fn test_toolset_from_tools_boxed() {
    let tools: Vec<Box<dyn ToolDyn>> = vec![Box::new(Adder), Box::new(Subtracter)];
    let ts = ToolSet::from_tools_boxed(tools);
    assert_eq!(ts.len(), 2);
    assert!(ts.contains("add"));
    assert!(ts.contains("subtract"));
}

#[tokio::test]
async fn test_toolset_call_tool_error_propagation() {
    let mut ts = ToolSet::new();
    ts.add_tool(FailingTool);
    let result = ts.call("fail", "{}".to_string()).await;
    match result.unwrap_err() {
        ToolSetError::ToolCallError(ToolError::ToolCallError(e)) => {
            assert!(e.to_string().contains("Math error"));
        }
        other => panic!("Expected ToolCallError, got: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Tests: SyncTool convenience wrapper
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_sync_tool_basic() {
    let tool = SyncTool::new(
        "echo",
        "Echo the input",
        serde_json::json!({
            "type": "object",
            "properties": { "msg": { "type": "string" } }
        }),
        |args: serde_json::Value| -> Result<String, std::io::Error> {
            Ok(args["msg"].as_str().unwrap_or("").to_string())
        },
    );

    assert_eq!(Tool::name(&tool), "echo");
    let result = Tool::call(&tool, serde_json::json!({"msg": "hello"}))
        .await
        .unwrap();
    assert_eq!(result, "hello");
}

#[tokio::test]
async fn test_sync_tool_via_toolset() {
    let tool = SyncTool::new(
        "upper",
        "Uppercase a string",
        serde_json::json!({
            "type": "object",
            "properties": { "text": { "type": "string" } },
            "required": ["text"]
        }),
        |args: serde_json::Value| -> Result<String, std::io::Error> {
            let text = args["text"]
                .as_str()
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing text"))?;
            Ok(text.to_uppercase())
        },
    );

    let mut ts = ToolSet::new();
    ts.add_tool(tool);

    let result = ts
        .call("upper", r#"{"text": "hello world"}"#.to_string())
        .await
        .unwrap();
    assert_eq!(result, "HELLO WORLD");
}

#[tokio::test]
async fn test_sync_tool_error() {
    let tool = SyncTool::new(
        "fail_sync",
        "Always fails",
        serde_json::json!({"type": "object"}),
        |_args: serde_json::Value| -> Result<String, std::io::Error> {
            Err(std::io::Error::new(std::io::ErrorKind::Other, "intentional failure"))
        },
    );

    let mut ts = ToolSet::new();
    ts.add_tool(tool);

    let result = ts.call("fail_sync", "{}".to_string()).await;
    assert!(result.is_err());
}
