//! Evaluation and benchmarking demonstration.

use system_v_core::eval::{BenchmarkSuite, TestCase};

fn main() {
    println!("=== Evaluation Demo ===\n");

    let mut suite = BenchmarkSuite::new("math_agent_eval");

    // Add test cases
    suite.add_test(
        TestCase::new("addition", "What is 2 + 3?")
            .expect_contains("5")
            .with_max_tokens(50),
    );

    suite.add_test(
        TestCase::new("multiplication", "What is 6 * 7?")
            .expect_contains("42")
            .with_max_tokens(50),
    );

    suite.add_test(
        TestCase::new("greeting", "Say hello")
            .expect_contains("hello")
            .expect_contains("Hello")
            .with_max_tokens(100),
    );

    // Simulate agent responses and record results
    let test_cases = suite.test_cases.clone();
    for test in &test_cases {
        let mock_output = match test.name.as_str() {
            "addition" => "The answer is 5",
            "multiplication" => "6 times 7 equals 42",
            "greeting" => "Hello there!",
            _ => "I don't know",
        };

        let result = test.evaluate(mock_output, 20);
        println!("Test '{}': {}", test.name, if result.success { "PASS" } else { "FAIL" });
        if let Some(err) = &result.error {
            println!("  Error: {}", err);
        }
        suite.record_result(system_v_core::eval::EvalResult {
            agent_name: "math_agent".to_string(),
            task_name: test.name.clone(),
            metrics: result.metrics,
            duration: std::time::Duration::from_millis(100),
            success: result.success,
            error: result.error,
        });
    }

    // Print summary
    println!("\n{}", suite.summary());

    println!("\n=== Demo Complete ===");
}
