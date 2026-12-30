use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::{FilePath, ProjectPath, TokenCount};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: Uuid,
    pub event_type: EventType,
    pub timestamp: DateTime<Utc>,
    pub source: String,
    pub payload: EventPayload,
}

impl Event {
    pub fn new(event_type: EventType, source: impl Into<String>, payload: EventPayload) -> Self {
        Self {
            id: Uuid::new_v4(),
            event_type,
            timestamp: Utc::now(),
            source: source.into(),
            payload,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventType {
    // User events
    UserMessage,
    UserCancelled,

    // Context events
    ContextBuilding,
    ContextBuilt,
    ContextOverflow,

    // LLM events
    LlmRequestStarted,
    LlmResponseReceived,
    LlmStreamingToken,
    LlmError,

    // Patch events
    PatchParsing,
    PatchParsed,
    PatchValidating,
    PatchValidated,
    PatchApplying,
    PatchApplied,
    PatchReverted,
    PatchError,

    // Build events
    BuildStarted,
    BuildCompleted,
    BuildFailed,
    BuildFixing,

    // Session events
    SessionStarted,
    SessionEnded,
    SessionSaved,
    SessionLoaded,

    // Memory events
    MemoryStored,
    MemoryRetrieved,

    // Indexer events
    IndexerStarted,
    IndexerCompleted,
    FileChanged,

    // Terminal events
    ProcessStarted,
    ProcessCompleted,
    ProcessFailed,

    // System events
    ConfigLoaded,
    ConfigChanged,
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum EventPayload {
    // User
    UserMessage {
        content: String,
    },
    UserCancelled {
        reason: Option<String>,
    },

    // Context
    ContextBuilding {
        task: String,
    },
    ContextBuilt {
        files_count: usize,
        tokens_used: TokenCount,
    },
    ContextOverflow {
        used: TokenCount,
        budget: TokenCount,
    },

    // LLM
    LlmRequestStarted {
        model: String,
        prompt_tokens: TokenCount,
    },
    LlmResponseReceived {
        model: String,
        completion_tokens: TokenCount,
    },
    LlmStreamingToken {
        token: String,
    },
    LlmError {
        message: String,
        retry: bool,
    },

    // Patch
    PatchParsing {
        files: Vec<FilePath>,
    },
    PatchParsed {
        patch_count: usize,
    },
    PatchValidating {
        patch_count: usize,
    },
    PatchValidated {
        patch_count: usize,
        warnings: Vec<String>,
    },
    PatchApplying {
        patch_count: usize,
    },
    PatchApplied {
        files_modified: Vec<FilePath>,
    },
    PatchReverted {
        files_restored: Vec<FilePath>,
    },
    PatchError {
        message: String,
        recoverable: bool,
    },

    // Build
    BuildStarted {
        command: String,
    },
    BuildCompleted {
        duration_ms: u64,
        success: bool,
    },
    BuildFailed {
        error_count: usize,
        errors: Vec<BuildError>,
    },
    BuildFixing {
        error_count: usize,
    },

    // Session
    SessionStarted {
        session_id: Uuid,
        project: ProjectPath,
    },
    SessionEnded {
        session_id: Uuid,
        duration_secs: u64,
    },
    SessionSaved {
        session_id: Uuid,
        path: FilePath,
    },
    SessionLoaded {
        session_id: Uuid,
    },

    // Memory
    MemoryStored {
        key: String,
        category: String,
    },
    MemoryRetrieved {
        key: String,
        found: bool,
    },

    // Indexer
    IndexerStarted {
        file_count: usize,
    },
    IndexerCompleted {
        file_count: usize,
        duration_ms: u64,
    },
    FileChanged {
        path: FilePath,
        change_type: FileChangeType,
    },

    // Terminal
    ProcessStarted {
        pid: u32,
        command: String,
    },
    ProcessCompleted {
        pid: u32,
        exit_code: i32,
        duration_ms: u64,
    },
    ProcessFailed {
        pid: u32,
        exit_code: i32,
        stderr: String,
    },

    // System
    ConfigLoaded {
        path: FilePath,
    },
    ConfigChanged {
        key: String,
    },
    Shutdown {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildError {
    pub file: FilePath,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub message: String,
    pub severity: ErrorSeverity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileChangeType {
    Created,
    Modified,
    Deleted,
    Renamed,
}

pub trait EventHandler: Send + Sync {
    fn handle(&self, event: &Event) -> anyhow::Result<()>;
}

pub struct EventDispatcher {
    handlers: std::collections::HashMap<EventType, Vec<Box<dyn EventHandler>>>,
}

impl EventDispatcher {
    pub fn new() -> Self {
        Self {
            handlers: std::collections::HashMap::new(),
        }
    }

    pub fn subscribe(&mut self, event_type: EventType, handler: Box<dyn EventHandler>) {
        self.handlers.entry(event_type).or_default().push(handler);
    }

    pub fn dispatch(&self, event: &Event) -> anyhow::Result<()> {
        if let Some(handlers) = self.handlers.get(&event.event_type) {
            for handler in handlers {
                handler.handle(event)?;
            }
        }
        Ok(())
    }
}

impl Default for EventDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_creation() {
        let event = Event::new(
            EventType::UserMessage,
            "test",
            EventPayload::UserMessage {
                content: "hello".to_string(),
            },
        );
        assert_eq!(event.event_type, EventType::UserMessage);
        assert!(!event.id.is_nil());
    }

    #[test]
    fn test_event_serialization() {
        let event = Event::new(
            EventType::BuildCompleted,
            "test",
            EventPayload::BuildCompleted {
                duration_ms: 1500,
                success: true,
            },
        );

        let json = serde_json::to_string(&event).unwrap();
        let deserialized: Event = serde_json::from_str(&json).unwrap();
        assert_eq!(event.event_type, deserialized.event_type);
    }
}
