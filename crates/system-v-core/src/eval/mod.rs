//! Agent evaluation and benchmarking.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// An evaluation metric.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub unit: Option<String>,
}

/// Result of a single evaluation run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalResult {
    pub agent_name: String,
    pub task_name: String,
    pub metrics: Vec<Metric>,
    pub duration: Duration,
    pub success: bool,
    pub error: Option<String>,
}

/// A test case for evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCase {
    pub name: String,
    pub input: String,
    pub expected_output: Option<String>,
    pub expected_contains: Vec<String>,
    pub max_tokens: Option<usize>,
}

impl TestCase {
    pub fn new(name: &str, input: &str) -> Self {
        Self {
            name: name.to_string(),
            input: input.to_string(),
            expected_output: None,
            expected_contains: Vec::new(),
            max_tokens: None,
        }
    }

    /// Set expected exact output.
    pub fn expect_output(mut self, output: &str) -> Self {
        self.expected_output = Some(output.to_string());
        self
    }

    /// Set strings that should appear in the output.
    pub fn expect_contains(mut self, text: &str) -> Self {
        self.expected_contains.push(text.to_string());
        self
    }

    /// Set maximum token limit.
    pub fn with_max_tokens(mut self, tokens: usize) -> Self {
        self.max_tokens = Some(tokens);
        self
    }

    /// Evaluate output against expectations.
    pub fn evaluate(&self, output: &str, tokens_used: usize) -> EvalResult {
        let mut metrics = Vec::new();
        let mut success = true;
        let mut error = None;

        // Check exact match
        if let Some(expected) = &self.expected_output {
            let exact_match = output.trim() == expected.trim();
            metrics.push(Metric {
                name: "exact_match".to_string(),
                value: if exact_match { 1.0 } else { 0.0 },
                unit: None,
            });
            if !exact_match {
                success = false;
                error = Some(format!("Expected '{}', got '{}'", expected, output));
            }
        }

        // Check contains
        for expected in &self.expected_contains {
            let contains = output.contains(expected);
            metrics.push(Metric {
                name: format!("contains_{}", expected),
                value: if contains { 1.0 } else { 0.0 },
                unit: None,
            });
            if !contains {
                success = false;
                error = Some(format!("Output missing '{}'", expected));
            }
        }

        // Token usage
        metrics.push(Metric {
            name: "tokens_used".to_string(),
            value: tokens_used as f64,
            unit: Some("tokens".to_string()),
        });

        if let Some(max) = self.max_tokens {
            if tokens_used > max {
                success = false;
                error = Some(format!("Used {} tokens, max was {}", tokens_used, max));
            }
        }

        EvalResult {
            agent_name: String::new(),
            task_name: self.name.clone(),
            metrics,
            duration: Duration::default(),
            success,
            error,
        }
    }
}

/// Benchmark suite for evaluating agents.
pub struct BenchmarkSuite {
    pub name: String,
    pub test_cases: Vec<TestCase>,
    results: Vec<EvalResult>,
}

impl BenchmarkSuite {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            test_cases: Vec::new(),
            results: Vec::new(),
        }
    }

    /// Add a test case.
    pub fn add_test(&mut self, test: TestCase) {
        self.test_cases.push(test);
    }

    /// Record a result.
    pub fn record_result(&mut self, result: EvalResult) {
        self.results.push(result);
    }

    /// Get summary statistics.
    pub fn summary(&self) -> EvalSummary {
        let total = self.results.len();
        let passed = self.results.iter().filter(|r| r.success).count();
        let failed = total - passed;

        let avg_duration = if total > 0 {
            let total_dur: Duration = self.results.iter().map(|r| r.duration).sum();
            total_dur / total as u32
        } else {
            Duration::default()
        };

        let mut metric_averages = HashMap::new();
        let mut metric_counts: HashMap<String, usize> = HashMap::new();

        for result in &self.results {
            for metric in &result.metrics {
                let entry = metric_averages
                    .entry(metric.name.clone())
                    .or_insert(0.0);
                *entry += metric.value;
                *metric_counts.entry(metric.name.clone()).or_insert(0) += 1;
            }
        }

        for (name, count) in &metric_counts {
            if let Some(avg) = metric_averages.get_mut(name) {
                *avg /= *count as f64;
            }
        }

        EvalSummary {
            suite_name: self.name.clone(),
            total,
            passed,
            failed,
            pass_rate: if total > 0 {
                passed as f64 / total as f64
            } else {
                0.0
            },
            avg_duration,
            metric_averages,
        }
    }
}

/// Summary of evaluation results.
#[derive(Debug, Clone)]
pub struct EvalSummary {
    pub suite_name: String,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub pass_rate: f64,
    pub avg_duration: Duration,
    pub metric_averages: HashMap<String, f64>,
}

impl std::fmt::Display for EvalSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== {} ===", self.suite_name)?;
        writeln!(f, "Total: {}", self.total)?;
        writeln!(f, "Passed: {}", self.passed)?;
        writeln!(f, "Failed: {}", self.failed)?;
        writeln!(f, "Pass Rate: {:.1}%", self.pass_rate * 100.0)?;
        writeln!(f, "Avg Duration: {:?}", self.avg_duration)?;
        for (name, avg) in &self.metric_averages {
            writeln!(f, "  {}: {:.2}", name, avg)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_test_case() {
        let test = TestCase::new("math", "What is 2+2?")
            .expect_output("4")
            .expect_contains("4")
            .with_max_tokens(100);

        let result = test.evaluate("4", 10);
        assert!(result.success);

        let result = test.evaluate("The answer is 4", 10);
        assert!(!result.success); // exact match fails
    }

    #[test]
    fn test_test_case_contains() {
        let test = TestCase::new("greeting", "Hello")
            .expect_contains("Hello")
            .expect_contains("welcome");

        let result = test.evaluate("Hello and welcome!", 5);
        assert!(result.success, "Should pass: {:?}", result.error);

        let result = test.evaluate("Hello there", 5);
        assert!(!result.success, "Should fail: missing welcome");
    }

    #[test]
    fn test_benchmark_suite() {
        let mut suite = BenchmarkSuite::new("test_suite");
        suite.add_test(TestCase::new("t1", "input1"));
        suite.add_test(TestCase::new("t2", "input2"));

        suite.record_result(EvalResult {
            agent_name: "agent".to_string(),
            task_name: "t1".to_string(),
            metrics: vec![Metric {
                name: "accuracy".to_string(),
                value: 0.9,
                unit: None,
            }],
            duration: Duration::from_millis(100),
            success: true,
            error: None,
        });

        suite.record_result(EvalResult {
            agent_name: "agent".to_string(),
            task_name: "t2".to_string(),
            metrics: vec![Metric {
                name: "accuracy".to_string(),
                value: 0.7,
                unit: None,
            }],
            duration: Duration::from_millis(200),
            success: false,
            error: Some("failed".to_string()),
        });

        let summary = suite.summary();
        assert_eq!(summary.total, 2);
        assert_eq!(summary.passed, 1);
        assert_eq!(summary.failed, 1);
        assert!((summary.pass_rate - 0.5).abs() < 0.01);
    }
}
