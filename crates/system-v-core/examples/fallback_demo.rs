//! Model fallback demonstration.

use std::collections::HashMap;
use std::time::Duration;
use system_v_core::model::fallback::{FallbackConfig, ErrorClass, RetryRule};

fn main() {
    println!("=== Fallback Demo ===\n");

    // Configure retry rules
    let mut rules = HashMap::new();
    rules.insert(
        ErrorClass::RateLimit,
        RetryRule {
            max_retries: 3,
            base_delay: Duration::from_millis(100),
            fallback_on_exhaust: true,
        },
    );
    rules.insert(
        ErrorClass::Server,
        RetryRule {
            max_retries: 2,
            base_delay: Duration::from_millis(200),
            fallback_on_exhaust: true,
        },
    );

    let config = FallbackConfig {
        primary: "gpt-4".to_string(),
        fallbacks: vec![
            "gpt-3.5-turbo".to_string(),
            "claude-3-haiku".to_string(),
        ],
        rules,
    };

    println!("Fallback configuration:");
    println!("  Primary: {}", config.primary);
    println!("  Fallbacks: {:?}", config.fallbacks);
    println!("  Retry rules:");
    for (class, rule) in &config.rules {
        println!("    {:?}: {} retries, {:?} delay", class, rule.max_retries, rule.base_delay);
    }

    println!("\n=== Demo Complete ===");
}
