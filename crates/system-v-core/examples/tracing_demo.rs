//! Tracing demonstration.

use system_v_core::tracing::{SpanBuilder, TraceCollector};

fn main() {
    println!("=== Tracing Demo ===\n");

    let mut collector = TraceCollector::new();
    collector.start_trace("trace-001");

    // Simulate agent execution spans
    let span1 = SpanBuilder::new("trace-001", "agent.plan")
        .with_attribute("agent", "researcher")
        .finish_ok();
    println!("Created span: {} ({}ms)", span1.name, span1.duration_ms);
    collector.add_span(span1);

    let span2 = SpanBuilder::new("trace-001", "llm.call")
        .with_attribute("model", "gpt-4")
        .with_attribute("tokens", "150")
        .finish_ok();
    println!("Created span: {} ({}ms)", span2.name, span2.duration_ms);
    collector.add_span(span2);

    let span3 = SpanBuilder::new("trace-001", "tool.execute")
        .with_attribute("tool", "search")
        .finish_error("timeout");
    println!("Created span: {} ({}ms, error)", span3.name, span3.duration_ms);
    collector.add_span(span3);

    let trace = collector.finish_trace().unwrap();
    println!("\nTrace summary:");
    println!("  Trace ID: {}", trace.trace_id);
    println!("  Spans: {}", trace.spans.len());
    println!("  Has errors: {}", trace.has_errors());
    println!("  Total duration: {:?}", trace.total_duration());

    println!("\n=== Demo Complete ===");
}
