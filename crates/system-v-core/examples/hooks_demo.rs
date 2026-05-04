//! Hooks demonstration.

use system_v_core::hooks::{Hook, HookContext, HookResult, HookSystem, LoggingHook};

struct TimingHook {
    name: String,
}

impl Hook for TimingHook {
    fn name(&self) -> &str { &self.name }
    fn pre_tool(&self, _ctx: &HookContext) -> HookResult {
        println!("[{}] Before tool execution", self.name);
        HookResult::Continue
    }
    fn post_tool(&self, _ctx: &HookContext, _output: &str) -> HookResult {
        println!("[{}] After tool execution", self.name);
        HookResult::Continue
    }
}

fn main() {
    println!("=== Hooks Demo ===\n");

    let mut system = HookSystem::new();
    system.add(LoggingHook::new("logger"));
    system.add(TimingHook { name: "timing".to_string() });

    let ctx = HookContext {
        tool_name: Some("search".to_string()),
        model_name: None,
        input: "query".to_string(),
        metadata: Default::default(),
    };

    println!("Running pre-tool hooks:");
    let result = system.run_pre_tool(&ctx);
    println!("Result: {:?}", result);

    println!("\nRunning post-tool hooks:");
    let result = system.run_post_tool(&ctx, "search results");
    println!("Result: {:?}", result);

    println!("\n=== Demo Complete ===");
}
