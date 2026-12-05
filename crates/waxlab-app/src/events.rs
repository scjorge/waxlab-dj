//! Where use cases publish what happens (task 3.3).
//!
//! Events are the JSON messages the frontend already understands; their shape is typed in phase 4.
//! Sending never fails for the use case: a closed connection just drops the event.

use serde_json::Value;
use std::sync::{Arc, Mutex};

pub trait EventSink: Send + Sync {
    fn emit(&self, event: Value);
}

/// Shared handle given to use cases
pub type Events = Arc<dyn EventSink>;

/// The websocket background channel
impl EventSink for tokio::sync::mpsc::UnboundedSender<Value> {
    fn emit(&self, event: Value) {
        let _ = self.send(event);
    }
}

/// Keeps every event, for tests
#[derive(Default)]
pub struct RecordingSink(Mutex<Vec<Value>>);

impl RecordingSink {
    pub fn new() -> Arc<RecordingSink> {
        Arc::new(RecordingSink::default())
    }

    pub fn events(&self) -> Vec<Value> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// The `action` field of every event, in order
    pub fn actions(&self) -> Vec<String> {
        self.events()
            .iter()
            .map(|e| e["action"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    /// Events whose `action` is `action`
    pub fn of(&self, action: &str) -> Vec<Value> {
        self.events().into_iter().filter(|e| e["action"] == action).collect()
    }
}

impl EventSink for RecordingSink {
    fn emit(&self, event: Value) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn recorder_keeps_order_and_filters() {
        let r = RecordingSink::new();
        let sink: Events = r.clone();
        sink.emit(json!({"action": "a", "n": 1}));
        sink.emit(json!({"action": "b"}));
        sink.emit(json!({"action": "a", "n": 2}));
        assert_eq!(r.actions(), ["a", "b", "a"]);
        assert_eq!(r.of("a").len(), 2);
    }

    #[test]
    fn closed_channel_is_ignored() {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<Value>();
        drop(rx);
        tx.emit(json!({"action": "x"}));
    }
}
