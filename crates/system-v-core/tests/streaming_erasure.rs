//! Tests for streaming type erasure: StreamedAssistantContent -> StreamEvent conversion.

use futures::StreamExt;
use system_v_core::model::{StreamEvent, CompletionModelDyn, StreamingExt};
use rig_core::streaming::StreamedAssistantContent;
use rig_core::completion::CompletionError as RigCompletionError;

/// Helper to create a text streaming item
fn text_item(text: &str) -> Result<StreamedAssistantContent<()>, RigCompletionError> {
    Ok(StreamedAssistantContent::text(text))
}

/// Helper to create an error item
fn error_item(msg: &str) -> Result<StreamedAssistantContent<()>, RigCompletionError> {
    Err(RigCompletionError::ProviderError(msg.to_string()))
}

#[tokio::test]
async fn test_content_delta_conversion() {
    use futures::stream;

    let items = vec![text_item("Hello"), text_item(" world")];
    let s = stream::iter(items);
    let events: Vec<StreamEvent> = s.into_stream_events().collect().await;

    assert_eq!(events.len(), 2);
    match &events[0] {
        StreamEvent::ContentDelta { text } => assert_eq!(text, "Hello"),
        other => panic!("Expected ContentDelta, got {:?}", other),
    }
    match &events[1] {
        StreamEvent::ContentDelta { text } => assert_eq!(text, " world"),
        other => panic!("Expected ContentDelta, got {:?}", other),
    }
}

#[tokio::test]
async fn test_error_conversion() {
    use futures::stream;

    let items = vec![error_item("rate limited")];
    let s = stream::iter(items);
    let events: Vec<StreamEvent> = s.into_stream_events().collect().await;

    assert_eq!(events.len(), 1);
    match &events[0] {
        StreamEvent::Error { error } => {
            assert!(error.to_string().contains("rate limited"));
        }
        other => panic!("Expected Error, got {:?}", other),
    }
}

#[tokio::test]
async fn test_mixed_stream() {
    use futures::stream;

    let items = vec![
        text_item("Hello"),
        text_item(" world"),
        error_item("oops"),
    ];
    let s = stream::iter(items);
    let events: Vec<StreamEvent> = s.into_stream_events().collect().await;

    assert_eq!(events.len(), 3);
    assert!(matches!(&events[0], StreamEvent::ContentDelta { text } if text == "Hello"));
    assert!(matches!(&events[1], StreamEvent::ContentDelta { text } if text == " world"));
    assert!(matches!(&events[2], StreamEvent::Error { .. }));
}

#[test]
fn test_completion_model_dyn_is_object_safe() {
    fn _assert_object_safe(_: &dyn CompletionModelDyn) {}
    fn _assert_box_object_safe(_: Box<dyn CompletionModelDyn>) {}
    fn _assert_arc_object_safe(_: std::sync::Arc<dyn CompletionModelDyn>) {}
}
