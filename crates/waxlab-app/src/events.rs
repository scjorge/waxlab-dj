//! Where use cases publish what happens (task 3.3).
//!
//! Events are the JSON messages the frontend understands. Since phase 4 (ADR 006) each feature
//! builds them with its typed event enum (`#[serde(tag = "action")]`, exported to TypeScript), and
//! an event becomes the sink's JSON when it's emitted (`Value::from(event)`).
//! Sending never fails for the use case: a closed connection just drops the event.

use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use ts_rs::TS;

/// A typed event as the JSON the sink carries. Serializing these plain structs can't fail; if it
/// ever did, the frontend gets an `error` event instead of nothing.
pub fn to_value<E: Serialize>(event: &E) -> Value {
    serde_json::to_value(event).unwrap_or_else(|e| {
        serde_json::to_value(CommonEvent::Error {
            message: format!("event: {e}"),
            code: None,
            params: None,
        })
        .unwrap_or(Value::Null)
    })
}

/// `impl From<Event> for serde_json::Value` for typed event enums
#[macro_export]
macro_rules! event_value {
    ($($t:ty),* $(,)?) => {
        $(impl From<$t> for serde_json::Value {
            fn from(event: $t) -> serde_json::Value {
                $crate::events::to_value(&event)
            }
        })*
    };
}

/// Outcome of a one-off operation (`status: "ok" | "error"`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Ok,
    Error,
}

/// The outcome of a job that writes one file: `{status: "ok", outputPath}` or
/// `{status: "error", error}`
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum FileOutcome {
    #[serde(rename_all = "camelCase")]
    Ok { output_path: std::path::PathBuf },
    Error {
        error: String,
        /// Translatable form of `error` (`errors.<code>`), when the app knows the error
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        code: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        params: Option<BTreeMap<String, String>>,
    },
}

impl FileOutcome {
    /// An error with only a text
    pub fn error(message: impl Into<String>) -> FileOutcome {
        FileOutcome::Error {
            error: message.into(),
            code: None,
            params: None,
        }
    }
}

impl From<anyhow::Result<std::path::PathBuf>> for FileOutcome {
    fn from(result: anyhow::Result<std::path::PathBuf>) -> Self {
        match result {
            Ok(output_path) => FileOutcome::Ok { output_path },
            Err(e) => {
                let code = crate::errors::describe_anyhow(&e);
                FileOutcome::Error {
                    error: e.to_string(),
                    code: code.as_ref().map(|c| c.code.to_string()),
                    params: code.map(|c| c.params),
                }
            }
        }
    }
}

/// Events any feature can answer
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum CommonEvent {
    /// Something failed; shown to the user. `code` (`errors.<code>` in the client) and `params`
    /// when the app knows the error, so the message is translated (phase 5.2)
    Error {
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        code: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        params: Option<BTreeMap<String, String>>,
    },
    /// A message for the user (a toast)
    Notify { message: String },
}

impl CommonEvent {
    /// An error with only a text (see `failure` for errors the app may know)
    pub fn error(e: impl std::fmt::Display) -> Value {
        CommonEvent::Error {
            message: e.to_string(),
            code: None,
            params: None,
        }
        .into()
    }

    /// An error with its translatable code when the app knows it (disk, ffmpeg)
    pub fn failure(e: &anyhow::Error) -> Value {
        let code = crate::errors::describe_anyhow(e);
        CommonEvent::Error {
            message: e.to_string(),
            code: code.as_ref().map(|c| c.code.to_string()),
            params: code.map(|c| c.params),
        }
        .into()
    }

    pub fn notify(message: impl Into<String>) -> Value {
        CommonEvent::Notify {
            message: message.into(),
        }
        .into()
    }
}

event_value!(CommonEvent);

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
