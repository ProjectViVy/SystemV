//! Tracing and observability for agents.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// A trace span representing a unit of work.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Span {
    pub trace_id: String,
    pub span_id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub attributes: HashMap<String, String>,
    pub start_time: u64,
    pub duration_ms: u64,
    pub status: SpanStatus,
    pub events: Vec<SpanEvent>,
}

/// Status of a span.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SpanStatus {
    Ok,
    Error { message: String },
}

/// An event within a span.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanEvent {
    pub name: String,
    pub timestamp: u64,
    pub attributes: HashMap<String, String>,
}

/// A complete trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    pub trace_id: String,
    pub spans: Vec<Span>,
}

impl Trace {
    pub fn new(trace_id: &str) -> Self {
        Self {
            trace_id: trace_id.to_string(),
            spans: Vec::new(),
        }
    }

    /// Add a span to the trace.
    pub fn add_span(&mut self, span: Span) {
        self.spans.push(span);
    }

    /// Get the total duration of the trace.
    pub fn total_duration(&self) -> Duration {
        let max_end = self
            .spans
            .iter()
            .map(|s| s.start_time + s.duration_ms)
            .max()
            .unwrap_or(0);
        let min_start = self.spans.iter().map(|s| s.start_time).min().unwrap_or(0);
        Duration::from_millis(max_end - min_start)
    }

    /// Get spans by name.
    pub fn spans_named(&self, name: &str) -> Vec<&Span> {
        self.spans.iter().filter(|s| s.name == name).collect()
    }

    /// Check if any span has an error.
    pub fn has_errors(&self) -> bool {
        self.spans
            .iter()
            .any(|s| matches!(s.status, SpanStatus::Error { .. }))
    }
}

/// Builder for creating spans.
pub struct SpanBuilder {
    trace_id: String,
    span_id: String,
    parent_id: Option<String>,
    name: String,
    attributes: HashMap<String, String>,
    start: Instant,
    events: Vec<SpanEvent>,
}

impl SpanBuilder {
    pub fn new(trace_id: &str, name: &str) -> Self {
        Self {
            trace_id: trace_id.to_string(),
            span_id: uuid_v4(),
            parent_id: None,
            name: name.to_string(),
            attributes: HashMap::new(),
            start: Instant::now(),
            events: Vec::new(),
        }
    }

    /// Set parent span ID.
    pub fn with_parent(mut self, parent_id: &str) -> Self {
        self.parent_id = Some(parent_id.to_string());
        self
    }

    /// Add an attribute.
    pub fn with_attribute(mut self, key: &str, value: &str) -> Self {
        self.attributes.insert(key.to_string(), value.to_string());
        self
    }

    /// Add an event.
    pub fn with_event(mut self, name: &str, attrs: HashMap<String, String>) -> Self {
        self.events.push(SpanEvent {
            name: name.to_string(),
            timestamp: now_millis(),
            attributes: attrs,
        });
        self
    }

    /// Finish the span with an OK status.
    pub fn finish_ok(self) -> Span {
        self.finish(SpanStatus::Ok)
    }

    /// Finish the span with an error status.
    pub fn finish_error(self, message: &str) -> Span {
        self.finish(SpanStatus::Error {
            message: message.to_string(),
        })
    }

    fn finish(self, status: SpanStatus) -> Span {
        Span {
            trace_id: self.trace_id,
            span_id: self.span_id,
            parent_id: self.parent_id,
            name: self.name,
            attributes: self.attributes,
            start_time: now_millis(),
            duration_ms: self.start.elapsed().as_millis() as u64,
            status,
            events: self.events,
        }
    }
}

/// Collector for traces.
pub struct TraceCollector {
    traces: Vec<Trace>,
    current_trace: Option<Trace>,
}

impl TraceCollector {
    pub fn new() -> Self {
        Self {
            traces: Vec::new(),
            current_trace: None,
        }
    }

    /// Start a new trace.
    pub fn start_trace(&mut self, trace_id: &str) {
        if let Some(trace) = self.current_trace.take() {
            self.traces.push(trace);
        }
        self.current_trace = Some(Trace::new(trace_id));
    }

    /// Add a span to the current trace.
    pub fn add_span(&mut self, span: Span) {
        if let Some(trace) = &mut self.current_trace {
            trace.add_span(span);
        }
    }

    /// Finish the current trace and return it.
    pub fn finish_trace(&mut self) -> Option<Trace> {
        self.current_trace.take().map(|trace| {
            self.traces.push(trace.clone());
            trace
        })
    }

    /// Get all collected traces.
    pub fn traces(&self) -> &[Trace] {
        &self.traces
    }
}

impl Default for TraceCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// Simple UUID v4 generator (not cryptographically secure).
fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{:016x}", now)
}

fn now_millis() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_span_builder() {
        let span = SpanBuilder::new("trace-1", "test-span")
            .with_attribute("key", "value")
            .finish_ok();

        assert_eq!(span.trace_id, "trace-1");
        assert_eq!(span.name, "test-span");
        assert_eq!(span.attributes.get("key"), Some(&"value".to_string()));
        assert_eq!(span.status, SpanStatus::Ok);
    }

    #[test]
    fn test_span_error() {
        let span = SpanBuilder::new("trace-1", "failing-span")
            .finish_error("something went wrong");

        assert!(matches!(span.status, SpanStatus::Error { .. }));
    }

    #[test]
    fn test_trace() {
        let mut trace = Trace::new("trace-1");
        trace.add_span(SpanBuilder::new("trace-1", "span-1").finish_ok());
        trace.add_span(SpanBuilder::new("trace-1", "span-2").finish_ok());

        assert_eq!(trace.spans.len(), 2);
        assert!(!trace.has_errors());
    }

    #[test]
    fn test_trace_errors() {
        let mut trace = Trace::new("trace-1");
        trace.add_span(SpanBuilder::new("trace-1", "span-1").finish_ok());
        trace.add_span(
            SpanBuilder::new("trace-1", "span-2").finish_error("oops"),
        );

        assert!(trace.has_errors());
    }

    #[test]
    fn test_trace_collector() {
        let mut collector = TraceCollector::new();
        collector.start_trace("trace-1");
        collector.add_span(SpanBuilder::new("trace-1", "span-1").finish_ok());
        let trace = collector.finish_trace();

        assert!(trace.is_some());
        assert_eq!(collector.traces().len(), 1);
    }
}
