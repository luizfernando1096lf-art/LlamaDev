use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;

/// Debug event emitted at each pipeline step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugEvent {
    /// Pipeline step name (e.g., "open_workspace", "create_plan")
    pub step: String,

    /// Step number (1-8)
    pub step_number: u8,

    /// Status: "started", "completed", "error", "skipped"
    pub status: String,

    /// Milliseconds elapsed since pipeline start
    pub timestamp_ms: u64,

    /// Milliseconds for this specific step (only on completed/error)
    pub duration_ms: Option<u64>,

    /// Step-specific detail data
    pub details: DebugStepData,

    /// Error message if status == "error"
    pub error: Option<String>,
}

/// Step-specific debug data — each variant maps to one pipeline step.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum DebugStepData {
    /// Step 1: Workspace opened
    OpenWorkspace {
        workspace_path: String,
        files_found: Option<usize>,
    },

    /// Step 2: Plan created
    CreatePlan {
        task_count: usize,
        total_effort_secs: u64,
        task_names: Vec<String>,
    },

    /// Step 3: Plan validated
    ExecutePlan {
        completed_tasks: usize,
        failed_tasks: usize,
    },

    /// Step 4: Context built
    BuildContext {
        workspace_files: usize,
        filtered_files: usize,
        budgeted_files: usize,
        loaded_files: usize,
        total_tokens: usize,
        file_names: Vec<String>,
    },

    /// Step 5: Prompt assembled
    BuildPrompt {
        message_count: usize,
        estimated_tokens: usize,
        prompt_mode: String,
        user_message_preview: String,
    },

    /// Step 6: LLM response
    CallLlm {
        is_mock: bool,
        model: String,
        response_chars: usize,
        messages_sent: usize,
    },

    /// Step 7: Patches applied
    ApplyPatches {
        parsed_count: usize,
        valid_count: usize,
        applied_count: usize,
        failed_count: usize,
        files_modified: Vec<String>,
        files_failed: Vec<String>,
    },

    /// Step 8: Build result
    Build {
        command: Option<String>,
        exit_code: Option<i32>,
        stdout_chars: usize,
        stderr_chars: usize,
        success: bool,
    },

    /// Pipeline completed
    PipelineComplete {
        total_steps: usize,
        all_success: bool,
        permissions_granted: usize,
        permissions_denied: usize,
        context_files: usize,
        patches_count: usize,
    },

    /// Generic message (for future use)
    Info { message: String },
}

/// Trait for receiving debug events. Implementations decide how to output them.
pub trait DebugSink: Send + Sync {
    fn emit(&self, event: &DebugEvent);
}

/// A debug sink that prints JSON lines to stdout with `__DEBUG__` prefix.
/// Each line: `__DEBUG__{json}\n`
pub struct StdoutDebugSink {
    _start: Instant,
}

impl StdoutDebugSink {
    pub fn new(start: Instant) -> Self {
        Self { _start: start }
    }
}

impl DebugSink for StdoutDebugSink {
    fn emit(&self, event: &DebugEvent) {
        // Redact sensitive paths before emitting
        let mut redacted = event.clone();
        match &mut redacted.details {
            DebugStepData::OpenWorkspace { workspace_path, .. } => {
                *workspace_path = "***".to_string();
            }
            DebugStepData::BuildContext { file_names, .. } => {
                // Keep only file names, not full paths
                *file_names = file_names
                    .iter()
                    .map(|f| {
                        std::path::Path::new(f)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("***")
                            .to_string()
                    })
                    .collect();
            }
            DebugStepData::Build {
                command: Some(cmd), ..
            } => {
                *cmd = "***".to_string();
            }
            _ => {}
        }
        if let Ok(json) = serde_json::to_string(&redacted) {
            println!("__DEBUG__{}", json);
        }
    }
}

/// A no-op debug sink for when debug mode is disabled.
pub struct NoopDebugSink;

impl DebugSink for NoopDebugSink {
    fn emit(&self, _event: &DebugEvent) {}
}

/// Helper to build debug events with proper timestamps.
pub struct DebugEmitter {
    start: Instant,
    sink: Arc<dyn DebugSink>,
}

impl DebugEmitter {
    pub fn new(start: Instant, sink: Arc<dyn DebugSink>) -> Self {
        Self { start, sink }
    }

    pub fn start_step(&self, step_number: u8, step_name: &str, details: DebugStepData) {
        let event = DebugEvent {
            step: step_name.to_string(),
            step_number,
            status: "started".to_string(),
            timestamp_ms: self.start.elapsed().as_millis() as u64,
            duration_ms: None,
            details,
            error: None,
        };
        self.sink.emit(&event);
    }

    /// Emits an intermediate progress event for a long-running step.
    pub fn running_step(
        &self,
        step_number: u8,
        step_name: &str,
        step_start: Instant,
        details: DebugStepData,
    ) {
        let event = DebugEvent {
            step: step_name.to_string(),
            step_number,
            status: "running".to_string(),
            timestamp_ms: self.start.elapsed().as_millis() as u64,
            duration_ms: Some(step_start.elapsed().as_millis() as u64),
            details,
            error: None,
        };
        self.sink.emit(&event);
    }

    pub fn complete_step(
        &self,
        step_number: u8,
        step_name: &str,
        step_start: Instant,
        details: DebugStepData,
    ) {
        let event = DebugEvent {
            step: step_name.to_string(),
            step_number,
            status: "completed".to_string(),
            timestamp_ms: self.start.elapsed().as_millis() as u64,
            duration_ms: Some(step_start.elapsed().as_millis() as u64),
            details,
            error: None,
        };
        self.sink.emit(&event);
    }

    pub fn error_step(
        &self,
        step_number: u8,
        step_name: &str,
        step_start: Instant,
        details: DebugStepData,
        error: &str,
    ) {
        let event = DebugEvent {
            step: step_name.to_string(),
            step_number,
            status: "error".to_string(),
            timestamp_ms: self.start.elapsed().as_millis() as u64,
            duration_ms: Some(step_start.elapsed().as_millis() as u64),
            details,
            error: Some(error.to_string()),
        };
        self.sink.emit(&event);
    }

    pub fn skipped_step(&self, step_number: u8, step_name: &str, details: DebugStepData) {
        let event = DebugEvent {
            step: step_name.to_string(),
            step_number,
            status: "skipped".to_string(),
            timestamp_ms: self.start.elapsed().as_millis() as u64,
            duration_ms: None,
            details,
            error: None,
        };
        self.sink.emit(&event);
    }

    pub fn pipeline_complete(
        &self,
        total_steps: usize,
        all_success: bool,
        permissions_granted: usize,
        permissions_denied: usize,
        context_files: usize,
        patches_count: usize,
    ) {
        let details = DebugStepData::PipelineComplete {
            total_steps,
            all_success,
            permissions_granted,
            permissions_denied,
            context_files,
            patches_count,
        };
        let event = DebugEvent {
            step: "pipeline_complete".to_string(),
            step_number: 0,
            status: if all_success {
                "completed".to_string()
            } else {
                "error".to_string()
            },
            timestamp_ms: self.start.elapsed().as_millis() as u64,
            duration_ms: None,
            details,
            error: None,
        };
        self.sink.emit(&event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct TestSink {
        events: Mutex<Vec<DebugEvent>>,
    }

    impl TestSink {
        fn new() -> Self {
            Self {
                events: Mutex::new(Vec::new()),
            }
        }

        fn events(&self) -> Vec<DebugEvent> {
            self.events.lock().unwrap().clone()
        }
    }

    impl DebugSink for TestSink {
        fn emit(&self, event: &DebugEvent) {
            self.events.lock().unwrap().push(event.clone());
        }
    }

    #[test]
    fn test_debug_event_serialization() {
        let event = DebugEvent {
            step: "open_workspace".to_string(),
            step_number: 1,
            status: "started".to_string(),
            timestamp_ms: 0,
            duration_ms: None,
            details: DebugStepData::OpenWorkspace {
                workspace_path: "/tmp/test".to_string(),
                files_found: None,
            },
            error: None,
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("open_workspace"));
        assert!(json.contains("started"));
        assert!(json.contains("/tmp/test"));

        let deserialized: DebugEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.step, "open_workspace");
        assert_eq!(deserialized.step_number, 1);
    }

    #[test]
    fn test_debug_emitter_captures_events() {
        let sink = Arc::new(TestSink::new());
        let start = Instant::now();
        let emitter = DebugEmitter::new(start, sink.clone());

        emitter.start_step(
            1,
            "open_workspace",
            DebugStepData::OpenWorkspace {
                workspace_path: "/test".to_string(),
                files_found: None,
            },
        );

        let events = sink.events();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].step, "open_workspace");
        assert_eq!(events[0].status, "started");
    }

    #[test]
    fn test_noop_sink_does_nothing() {
        let sink = NoopDebugSink;
        let event = DebugEvent {
            step: "test".to_string(),
            step_number: 1,
            status: "started".to_string(),
            timestamp_ms: 0,
            duration_ms: None,
            details: DebugStepData::Info {
                message: "test".to_string(),
            },
            error: None,
        };
        // Should not panic
        sink.emit(&event);
    }

    #[test]
    fn test_all_step_data_variants_serialize() {
        let variants = vec![
            DebugStepData::OpenWorkspace {
                workspace_path: "/test".to_string(),
                files_found: Some(5),
            },
            DebugStepData::CreatePlan {
                task_count: 3,
                total_effort_secs: 60,
                task_names: vec!["task1".to_string()],
            },
            DebugStepData::ExecutePlan {
                completed_tasks: 3,
                failed_tasks: 0,
            },
            DebugStepData::BuildContext {
                workspace_files: 10,
                filtered_files: 8,
                budgeted_files: 5,
                loaded_files: 5,
                total_tokens: 2000,
                file_names: vec!["main.rs".to_string()],
            },
            DebugStepData::BuildPrompt {
                message_count: 2,
                estimated_tokens: 2500,
                prompt_mode: "Code".to_string(),
                user_message_preview: "Fix bug".to_string(),
            },
            DebugStepData::CallLlm {
                is_mock: false,
                model: "qwen".to_string(),
                response_chars: 500,
                messages_sent: 2,
            },
            DebugStepData::ApplyPatches {
                parsed_count: 1,
                valid_count: 1,
                applied_count: 1,
                failed_count: 0,
                files_modified: vec!["src/main.rs".to_string()],
                files_failed: vec![],
            },
            DebugStepData::Build {
                command: Some("cargo build".to_string()),
                exit_code: Some(0),
                stdout_chars: 100,
                stderr_chars: 0,
                success: true,
            },
            DebugStepData::PipelineComplete {
                total_steps: 8,
                all_success: true,
                permissions_granted: 0,
                permissions_denied: 0,
                context_files: 5,
                patches_count: 1,
            },
            DebugStepData::Info {
                message: "test".to_string(),
            },
        ];

        for variant in variants {
            let json = serde_json::to_string(&variant).unwrap();
            let deserialized: DebugStepData = serde_json::from_str(&json).unwrap();
            // Verify round-trip by re-serializing
            let json2 = serde_json::to_string(&deserialized).unwrap();
            assert_eq!(json, json2);
        }
    }
}
