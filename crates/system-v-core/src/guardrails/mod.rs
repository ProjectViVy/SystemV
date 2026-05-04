//! Guardrails for input/output validation.

use serde::{Deserialize, Serialize};

/// Validation result.
#[derive(Debug, Clone)]
pub enum ValidationResult {
    /// Input/output is valid.
    Valid,
    /// Input/output is invalid with reason.
    Invalid(String),
    /// Input/output needs modification.
    Modify(String),
}

/// Trait for guardrail validators.
pub trait Guardrail: Send + Sync {
    /// Name of the guardrail.
    fn name(&self) -> &str;

    /// Validate input before sending to model.
    fn validate_input(&self, input: &str) -> ValidationResult;

    /// Validate output from model.
    fn validate_output(&self, output: &str) -> ValidationResult;
}

/// Guardrail that checks for forbidden content.
pub struct ContentFilter {
    pub name: String,
    pub forbidden_patterns: Vec<String>,
}

impl ContentFilter {
    pub fn new(name: &str, forbidden_patterns: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            forbidden_patterns,
        }
    }
}

impl Guardrail for ContentFilter {
    fn name(&self) -> &str {
        &self.name
    }

    fn validate_input(&self, input: &str) -> ValidationResult {
        let input_lower = input.to_lowercase();
        for pattern in &self.forbidden_patterns {
            if input_lower.contains(&pattern.to_lowercase()) {
                return ValidationResult::Invalid(format!(
                    "Input contains forbidden content: '{}'",
                    pattern
                ));
            }
        }
        ValidationResult::Valid
    }

    fn validate_output(&self, output: &str) -> ValidationResult {
        let output_lower = output.to_lowercase();
        for pattern in &self.forbidden_patterns {
            if output_lower.contains(&pattern.to_lowercase()) {
                return ValidationResult::Invalid(format!(
                    "Output contains forbidden content: '{}'",
                    pattern
                ));
            }
        }
        ValidationResult::Valid
    }
}

/// Guardrail that enforces length limits.
pub struct LengthLimit {
    pub name: String,
    pub max_input_length: usize,
    pub max_output_length: usize,
}

impl LengthLimit {
    pub fn new(name: &str, max_input_length: usize, max_output_length: usize) -> Self {
        Self {
            name: name.to_string(),
            max_input_length,
            max_output_length,
        }
    }
}

impl Guardrail for LengthLimit {
    fn name(&self) -> &str {
        &self.name
    }

    fn validate_input(&self, input: &str) -> ValidationResult {
        if input.len() > self.max_input_length {
            ValidationResult::Invalid(format!(
                "Input length {} exceeds maximum {}",
                input.len(),
                self.max_input_length
            ))
        } else {
            ValidationResult::Valid
        }
    }

    fn validate_output(&self, output: &str) -> ValidationResult {
        if output.len() > self.max_output_length {
            ValidationResult::Modify(format!(
                "Output length {} exceeds maximum {}",
                output.len(),
                self.max_output_length
            ))
        } else {
            ValidationResult::Valid
        }
    }
}

/// Guardrail system that manages multiple guardrails.
pub struct GuardrailSystem {
    guardrails: Vec<Box<dyn Guardrail>>,
}

impl GuardrailSystem {
    pub fn new() -> Self {
        Self {
            guardrails: Vec::new(),
        }
    }

    /// Add a guardrail.
    pub fn add(&mut self, guardrail: impl Guardrail + 'static) {
        self.guardrails.push(Box::new(guardrail));
    }

    /// Validate input against all guardrails.
    pub fn validate_input(&self, input: &str) -> Vec<(String, ValidationResult)> {
        self.guardrails
            .iter()
            .map(|g| (g.name().to_string(), g.validate_input(input)))
            .filter(|(_, r)| !matches!(r, ValidationResult::Valid))
            .collect()
    }

    /// Validate output against all guardrails.
    pub fn validate_output(&self, output: &str) -> Vec<(String, ValidationResult)> {
        self.guardrails
            .iter()
            .map(|g| (g.name().to_string(), g.validate_output(output)))
            .filter(|(_, r)| !matches!(r, ValidationResult::Valid))
            .collect()
    }
}

impl Default for GuardrailSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_filter() {
        let filter = ContentFilter::new("test", vec!["forbidden".to_string()]);

        assert!(matches!(
            filter.validate_input("Hello world"),
            ValidationResult::Valid
        ));
        assert!(matches!(
            filter.validate_input("This is forbidden content"),
            ValidationResult::Invalid(_)
        ));
    }

    #[test]
    fn test_length_limit() {
        let limit = LengthLimit::new("test", 100, 200);

        assert!(matches!(
            limit.validate_input("short"),
            ValidationResult::Valid
        ));
        assert!(matches!(
            limit.validate_input(&"x".repeat(101)),
            ValidationResult::Invalid(_)
        ));
    }

    #[test]
    fn test_guardrail_system() {
        let mut system = GuardrailSystem::new();
        system.add(ContentFilter::new("content", vec!["bad".to_string()]));
        system.add(LengthLimit::new("length", 50, 100));

        let results = system.validate_input("Hello");
        assert!(results.is_empty());

        let results = system.validate_input("bad input");
        assert_eq!(results.len(), 1);
    }
}
