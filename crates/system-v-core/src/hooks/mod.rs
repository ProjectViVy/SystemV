//! Hooks system for pre/post tool execution and model calls.

use serde::{Deserialize, Serialize};

/// Hook execution context.
#[derive(Debug, Clone)]
pub struct HookContext {
    pub tool_name: Option<String>,
    pub model_name: Option<String>,
    pub input: String,
    pub metadata: std::collections::HashMap<String, String>,
}

/// Hook result.
#[derive(Debug, Clone)]
pub enum HookResult {
    /// Continue execution.
    Continue,
    /// Modify the input/output.
    Modify(String),
    /// Stop execution with reason.
    Stop(String),
}

/// Trait for hooks.
pub trait Hook: Send + Sync {
    /// Name of the hook.
    fn name(&self) -> &str;

    /// Called before tool execution.
    fn pre_tool(&self, _ctx: &HookContext) -> HookResult {
        HookResult::Continue
    }

    /// Called after tool execution.
    fn post_tool(&self, _ctx: &HookContext, _output: &str) -> HookResult {
        HookResult::Continue
    }

    /// Called before model call.
    fn pre_model(&self, _ctx: &HookContext) -> HookResult {
        HookResult::Continue
    }

    /// Called after model call.
    fn post_model(&self, _ctx: &HookContext, _output: &str) -> HookResult {
        HookResult::Continue
    }
}

/// Logging hook that logs all events.
pub struct LoggingHook {
    pub name: String,
}

impl LoggingHook {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl Hook for LoggingHook {
    fn name(&self) -> &str {
        &self.name
    }

    fn pre_tool(&self, ctx: &HookContext) -> HookResult {
        if let Some(tool) = &ctx.tool_name {
            println!("[{}] Pre-tool: {}", self.name, tool);
        }
        HookResult::Continue
    }

    fn post_tool(&self, ctx: &HookContext, output: &str) -> HookResult {
        if let Some(tool) = &ctx.tool_name {
            println!("[{}] Post-tool: {} -> {}", self.name, tool, output.len());
        }
        HookResult::Continue
    }

    fn pre_model(&self, ctx: &HookContext) -> HookResult {
        if let Some(model) = &ctx.model_name {
            println!("[{}] Pre-model: {}", self.name, model);
        }
        HookResult::Continue
    }

    fn post_model(&self, ctx: &HookContext, output: &str) -> HookResult {
        if let Some(model) = &ctx.model_name {
            println!("[{}] Post-model: {} -> {}", self.name, model, output.len());
        }
        HookResult::Continue
    }
}

/// Hook system that manages multiple hooks.
pub struct HookSystem {
    hooks: Vec<Box<dyn Hook>>,
}

impl HookSystem {
    pub fn new() -> Self {
        Self {
            hooks: Vec::new(),
        }
    }

    /// Add a hook.
    pub fn add(&mut self, hook: impl Hook + 'static) {
        self.hooks.push(Box::new(hook));
    }

    /// Run pre-tool hooks.
    pub fn run_pre_tool(&self, ctx: &HookContext) -> HookResult {
        for hook in &self.hooks {
            match hook.pre_tool(ctx) {
                HookResult::Stop(reason) => return HookResult::Stop(reason),
                HookResult::Modify(new_input) => return HookResult::Modify(new_input),
                HookResult::Continue => continue,
            }
        }
        HookResult::Continue
    }

    /// Run post-tool hooks.
    pub fn run_post_tool(&self, ctx: &HookContext, output: &str) -> HookResult {
        for hook in &self.hooks {
            match hook.post_tool(ctx, output) {
                HookResult::Stop(reason) => return HookResult::Stop(reason),
                HookResult::Modify(new_output) => return HookResult::Modify(new_output),
                HookResult::Continue => continue,
            }
        }
        HookResult::Continue
    }

    /// Run pre-model hooks.
    pub fn run_pre_model(&self, ctx: &HookContext) -> HookResult {
        for hook in &self.hooks {
            match hook.pre_model(ctx) {
                HookResult::Stop(reason) => return HookResult::Stop(reason),
                HookResult::Modify(new_input) => return HookResult::Modify(new_input),
                HookResult::Continue => continue,
            }
        }
        HookResult::Continue
    }

    /// Run post-model hooks.
    pub fn run_post_model(&self, ctx: &HookContext, output: &str) -> HookResult {
        for hook in &self.hooks {
            match hook.post_model(ctx, output) {
                HookResult::Stop(reason) => return HookResult::Stop(reason),
                HookResult::Modify(new_output) => return HookResult::Modify(new_output),
                HookResult::Continue => continue,
            }
        }
        HookResult::Continue
    }
}

impl Default for HookSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestHook {
        name: String,
    }

    impl Hook for TestHook {
        fn name(&self) -> &str {
            &self.name
        }

        fn pre_tool(&self, _ctx: &HookContext) -> HookResult {
            HookResult::Continue
        }
    }

    #[test]
    fn test_hook_system() {
        let mut system = HookSystem::new();
        system.add(TestHook {
            name: "test".to_string(),
        });

        let ctx = HookContext {
            tool_name: Some("my_tool".to_string()),
            model_name: None,
            input: "test".to_string(),
            metadata: std::collections::HashMap::new(),
        };

        assert!(matches!(system.run_pre_tool(&ctx), HookResult::Continue));
    }

    #[test]
    fn test_logging_hook() {
        let hook = LoggingHook::new("logger");
        let ctx = HookContext {
            tool_name: Some("test_tool".to_string()),
            model_name: None,
            input: "test".to_string(),
            metadata: std::collections::HashMap::new(),
        };

        assert!(matches!(hook.pre_tool(&ctx), HookResult::Continue));
    }
}
