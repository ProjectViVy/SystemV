//! Tool abstraction for system-v.
//!
//! The [Tool] trait defines a type-safe interface for creating tools that can
//! be used by agents. The [ToolDyn] trait is an object-safe wrapper enabling
//! dynamic dispatch. [ToolSet] provides runtime tool registration and dispatch.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// Type alias for a boxed future with a lifetime, used by [`ToolDyn`].
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

use serde::{Deserialize, Serialize};

// Re-export ToolDefinition from model module (already defined there).
pub use crate::model::ToolDefinition;

// ---------------------------------------------------------------------------
// ToolError
// ---------------------------------------------------------------------------

/// Errors that can occur during tool execution.
#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    /// Error returned by the tool's `call` method.
    #[error("ToolCallError: {0}")]
    ToolCallError(Box<dyn std::error::Error + Send + Sync>),
    /// Error caused by JSON serialization or deserialization.
    #[error("JsonError: {0}")]
    JsonError(#[from] serde_json::Error),
}

// ---------------------------------------------------------------------------
// Tool — user-implementable trait (type-safe)
// ---------------------------------------------------------------------------

/// Trait that represents an LLM tool.
///
/// Implement this trait for your tool. The associated types provide compile-time
/// type safety for arguments and output. Use [`ToolDyn`] for dynamic dispatch.
///
/// # Example
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use system_v_core::tool::{BoxFuture, Tool, ToolDefinition};
///
/// #[derive(Deserialize)]
/// struct AddArgs {
///     x: i32,
///     y: i32,
/// }
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("Math error")]
/// struct MathError;
///
/// struct Adder;
///
/// impl Tool for Adder {
///     const NAME: &'static str = "add";
///     type Error = MathError;
///     type Args = AddArgs;
///     type Output = i32;
///
///     fn definition<'a>(&'a self, _prompt: String) -> BoxFuture<'a, ToolDefinition> {
///         Box::pin(async {
///             ToolDefinition {
///                 name: "add".to_string(),
///                 description: "Add x and y together".to_string(),
///                 parameters: serde_json::json!({
///                     "type": "object",
///                     "properties": {
///                         "x": { "type": "number" },
///                         "y": { "type": "number" }
///                     },
///                     "required": ["x", "y"]
///                 }),
///             }
///         })
///     }
///
///     fn call<'a>(&'a self, args: AddArgs) -> BoxFuture<'a, Result<i32, MathError>> {
///         Box::pin(async move { Ok(args.x + args.y) })
///     }
/// }
/// ```
pub trait Tool: Send + Sync + 'static {
    /// The name of the tool. Must be unique within a [`ToolSet`].
    const NAME: &'static str;

    /// The error type returned by `call`.
    type Error: std::error::Error + Send + Sync + 'static;
    /// The arguments type, deserialized from JSON before `call`.
    type Args: for<'a> Deserialize<'a> + Send + Sync;
    /// The output type, serialized to JSON after `call`.
    type Output: Serialize;

    /// Returns the tool name. Defaults to `Self::NAME`.
    fn name(&self) -> String {
        Self::NAME.to_string()
    }

    /// Returns the tool definition. The prompt can be used to tailor the
    /// definition to the specific use case.
    fn definition<'a>(&'a self, prompt: String) -> BoxFuture<'a, ToolDefinition>;

    /// Executes the tool with typed arguments.
    fn call<'a>(&'a self, args: Self::Args) -> BoxFuture<'a, Result<Self::Output, Self::Error>>;
}

// ---------------------------------------------------------------------------
// ToolDyn — object-safe wrapper for dynamic dispatch
// ---------------------------------------------------------------------------

/// Object-safe wrapper trait for [`Tool`]. Use this when you need to store
/// heterogeneous tools in a collection (e.g., `Vec<Box<dyn ToolDyn>>`).
pub trait ToolDyn: Send + Sync {
    /// Returns the tool name used for dispatch.
    fn name(&self) -> String;

    /// Returns the tool definition.
    fn definition<'a>(&'a self, prompt: String) -> BoxFuture<'a, ToolDefinition>;

    /// Calls the tool with JSON-encoded arguments and returns a JSON-encoded result.
    fn call<'a>(&'a self, args: String) -> BoxFuture<'a, Result<String, ToolError>>;
}

/// Serialize a tool output to a string. If the output is already a JSON string,
/// return it verbatim; otherwise serialize the JSON value.
fn serialize_tool_output(output: impl Serialize) -> serde_json::Result<String> {
    match serde_json::to_value(output)? {
        serde_json::Value::String(text) => Ok(text),
        value => Ok(value.to_string()),
    }
}

impl<T: Tool> ToolDyn for T {
    fn name(&self) -> String {
        Tool::name(self)
    }

    fn definition<'a>(&'a self, prompt: String) -> BoxFuture<'a, ToolDefinition> {
        Tool::definition(self, prompt)
    }

    fn call<'a>(&'a self, args: String) -> BoxFuture<'a, Result<String, ToolError>> {
        Box::pin(async move {
            let parsed: T::Args = serde_json::from_str(&args)?;
            let output = Tool::call(self, parsed)
                .await
                .map_err(|e| ToolError::ToolCallError(Box::new(e)))?;
            serialize_tool_output(output).map_err(ToolError::JsonError)
        })
    }
}

// ---------------------------------------------------------------------------
// ToolSetError
// ---------------------------------------------------------------------------

/// Errors returned by [`ToolSet`] operations.
#[derive(Debug, thiserror::Error)]
pub enum ToolSetError {
    /// Error returned by the tool.
    #[error("ToolCallError: {0}")]
    ToolCallError(#[from] ToolError),

    /// No tool registered with the given name.
    #[error("ToolNotFoundError: {0}")]
    ToolNotFoundError(String),

    /// JSON serialization or deserialization failed.
    #[error("JsonError: {0}")]
    JsonError(#[from] serde_json::Error),
}

// ---------------------------------------------------------------------------
// ToolSet — runtime tool registry
// ---------------------------------------------------------------------------

/// A set of tools that can be used by an agent.
///
/// Tools are keyed by name and dispatched at runtime via dynamic dispatch.
#[derive(Default)]
pub struct ToolSet {
    tools: HashMap<String, Arc<dyn ToolDyn>>,
}

impl ToolSet {
    /// Create an empty `ToolSet`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a `ToolSet` from a list of tools.
    pub fn from_tools(tools: Vec<impl ToolDyn + 'static>) -> Self {
        let mut toolset = Self::default();
        for tool in tools {
            toolset.add_tool(tool);
        }
        toolset
    }

    /// Create a `ToolSet` from boxed dynamically-dispatched tools.
    pub fn from_tools_boxed(tools: Vec<Box<dyn ToolDyn + 'static>>) -> Self {
        let mut toolset = Self::default();
        for tool in tools {
            toolset.add_tool_boxed(tool);
        }
        toolset
    }

    /// Add a tool to the set.
    pub fn add_tool(&mut self, tool: impl ToolDyn + 'static) {
        self.tools.insert(tool.name(), Arc::new(tool));
    }

    /// Add a boxed tool to the set.
    pub fn add_tool_boxed(&mut self, tool: Box<dyn ToolDyn>) {
        self.tools.insert(tool.name(), Arc::from(tool));
    }

    /// Check if the set contains a tool with the given name.
    pub fn contains(&self, name: &str) -> bool {
        self.tools.contains_key(name)
    }

    /// Remove a tool by name. Missing tools are silently ignored.
    pub fn delete_tool(&mut self, name: &str) {
        self.tools.remove(name);
    }

    /// Merge another `ToolSet` into this one.
    pub fn add_tools(&mut self, other: ToolSet) {
        self.tools.extend(other.tools);
    }

    /// Return the number of tools in the set.
    pub fn len(&self) -> usize {
        self.tools.len()
    }

    /// Return whether the set is empty.
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }

    /// Return definitions for all registered tools.
    pub async fn get_tool_definitions(&self) -> Result<Vec<ToolDefinition>, ToolSetError> {
        let mut defs = Vec::new();
        for tool in self.tools.values() {
            let def = tool.definition(String::new()).await;
            defs.push(def);
        }
        Ok(defs)
    }

    /// Call a tool by name with JSON-encoded arguments.
    pub async fn call(&self, name: &str, args: String) -> Result<String, ToolSetError> {
        if let Some(tool) = self.tools.get(name) {
            Ok(tool.call(args).await?)
        } else {
            Err(ToolSetError::ToolNotFoundError(name.to_string()))
        }
    }
}

// ---------------------------------------------------------------------------
// AsyncTool / SyncTool — convenience wrappers
// ---------------------------------------------------------------------------

/// A wrapper that turns a sync function into a [`Tool`] implementation.
///
/// This is useful for tools that don't need async execution. The function
/// is called synchronously inside an async block.
///
/// # Example
///
/// ```
/// use system_v_core::tool::{SyncTool, ToolSet};
/// use std::fmt;
///
/// #[derive(Debug)]
/// struct MyError(String);
/// impl fmt::Display for MyError {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "{}", self.0)
///     }
/// }
/// impl std::error::Error for MyError {}
///
/// let tool = SyncTool::new(
///     "greet",
///     "Greet someone by name",
///     serde_json::json!({
///         "type": "object",
///         "properties": { "name": { "type": "string" } },
///         "required": ["name"]
///     }),
///     |args: serde_json::Value| -> Result<String, MyError> {
///         let name = args["name"].as_str().unwrap_or("world");
///         Ok(format!("Hello, {}!", name))
///     },
/// );
///
/// let mut toolset = ToolSet::new();
/// toolset.add_tool(tool);
/// ```
pub struct SyncTool<F> {
    name: String,
    desc: String,
    params: serde_json::Value,
    func: F,
}

impl<F> SyncTool<F> {
    /// Create a new `SyncTool`.
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
        func: F,
    ) -> Self {
        Self {
            name: name.into(),
            desc: description.into(),
            params: parameters,
            func,
        }
    }
}

impl<F, E> Tool for SyncTool<F>
where
    F: Fn(serde_json::Value) -> Result<String, E> + Send + Sync + 'static,
    E: std::error::Error + Send + Sync + 'static,
{
    const NAME: &'static str = ""; // overridden by name()

    type Error = E;
    type Args = serde_json::Value;
    type Output = String;

    fn name(&self) -> String {
        self.name.clone()
    }

    fn definition<'a>(&'a self, _prompt: String) -> BoxFuture<'a, ToolDefinition> {
        let def = ToolDefinition {
            name: self.name.clone(),
            description: self.desc.clone(),
            parameters: self.params.clone(),
        };
        Box::pin(async move { def })
    }

    fn call<'a>(
        &'a self,
        args: serde_json::Value,
    ) -> BoxFuture<'a, Result<String, E>> {
        let result = (self.func)(args);
        Box::pin(async move { result })
    }
}
