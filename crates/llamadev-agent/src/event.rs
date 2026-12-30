use llamadev_common::events::{Event, EventPayload, EventType};
use llamadev_common::types::FilePath;

pub struct AgentEvent;

impl AgentEvent {
    pub fn user_message(content: &str) -> Event {
        Event::new(
            EventType::UserMessage,
            "agent",
            EventPayload::UserMessage {
                content: content.to_string(),
            },
        )
    }

    pub fn patch_applied(files: &[FilePath]) -> Event {
        Event::new(
            EventType::PatchApplied,
            "agent",
            EventPayload::PatchApplied {
                files_modified: files.to_vec(),
            },
        )
    }

    pub fn build_started(command: &str) -> Event {
        Event::new(
            EventType::BuildStarted,
            "agent",
            EventPayload::BuildStarted {
                command: command.to_string(),
            },
        )
    }

    pub fn build_completed(success: bool, duration_ms: u64) -> Event {
        Event::new(
            EventType::BuildCompleted,
            "agent",
            EventPayload::BuildCompleted {
                duration_ms,
                success,
            },
        )
    }

    pub fn context_built(files_count: usize, tokens_used: usize) -> Event {
        Event::new(
            EventType::ContextBuilt,
            "agent",
            EventPayload::ContextBuilt {
                files_count,
                tokens_used: llamadev_common::types::TokenCount::new(tokens_used),
            },
        )
    }

    pub fn llm_error(message: &str, retry: bool) -> Event {
        Event::new(
            EventType::LlmError,
            "agent",
            EventPayload::LlmError {
                message: message.to_string(),
                retry,
            },
        )
    }
}
