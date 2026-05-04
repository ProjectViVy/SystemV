//! Reasoning chain demonstration.

use system_v_core::reasoning::{ReasoningChain, ChainOfThoughtPrompt};

fn main() {
    println!("=== Reasoning Demo ===\n");

    // Create a reasoning chain
    let mut chain = ReasoningChain::new();

    chain.think("I need to solve: What is 15 * 17?");
    chain.act("Break it down", "15 * 17 = 15 * (10 + 7) = 150 + 105");
    chain.observe("150 + 105 = 255");
    chain.conclude("15 * 17 = 255");

    println!("Reasoning chain:");
    println!("{}", chain.format());

    // Chain-of-thought prompt
    println!("Chain-of-thought prompt:");
    let prompt = ChainOfThoughtPrompt::new(
        "You are a math tutor.",
        "Show your work step by step.",
    );

    let generated = prompt.generate("What is the square root of 144?");
    println!("{}", generated);

    println!("\n=== Demo Complete ===");
}
