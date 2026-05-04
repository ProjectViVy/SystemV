//! Guardrails demonstration.

use system_v_core::guardrails::{ContentFilter, GuardrailSystem, LengthLimit, ValidationResult};

fn main() {
    println!("=== Guardrails Demo ===\n");

    let mut system = GuardrailSystem::new();

    // Add content filter
    system.add(ContentFilter::new(
        "profanity",
        vec!["badword".to_string(), "forbidden".to_string()],
    ));

    // Add length limit
    system.add(LengthLimit::new("length", 100, 200));

    // Test valid input
    println!("Testing valid input:");
    let results = system.validate_input("Hello, how are you?");
    if results.is_empty() {
        println!("  ✓ Input is valid");
    } else {
        for (name, result) in results {
            println!("  ✗ {}: {:?}", name, result);
        }
    }

    // Test forbidden content
    println!("\nTesting forbidden content:");
    let results = system.validate_input("This contains badword in it");
    for (name, result) in results {
        match result {
            ValidationResult::Invalid(reason) => println!("  ✗ {}: {}", name, reason),
            _ => println!("  ✓ {}: valid", name),
        }
    }

    // Test long input
    println!("\nTesting long input:");
    let long_input = "x".repeat(150);
    let results = system.validate_input(&long_input);
    for (name, result) in results {
        match result {
            ValidationResult::Invalid(reason) => println!("  ✗ {}: {}", name, reason),
            _ => println!("  ✓ {}: valid", name),
        }
    }

    println!("\n=== Demo Complete ===");
}
