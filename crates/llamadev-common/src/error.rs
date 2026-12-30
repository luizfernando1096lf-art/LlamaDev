use std::path::PathBuf;
use thiserror::Error;

use crate::types::{FilePath, ProjectPath};

#[derive(Error, Debug)]
pub enum LlamaDevError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Project not found at {path}")]
    ProjectNotFound { path: PathBuf },

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Timeout after {ms}ms")]
    Timeout { ms: u64 },

    #[error("Operation cancelled")]
    Cancelled,

    // Connector errors
    #[error("Connection failed: {url}")]
    ConnectionFailed { url: String },

    #[error("Model not available: {name}")]
    ModelNotAvailable { name: String },

    #[error("Model returned error: {message}")]
    ModelError { message: String },

    #[error("Request failed: {message}")]
    RequestFailed { message: String },

    // Context errors
    #[error("Context too large: {used} tokens used, {budget} budget")]
    ContextOverflow { used: usize, budget: usize },

    #[error("No relevant files found for task")]
    NoRelevantFiles,

    // Patch errors
    #[error("Patch parsing failed: {message}")]
    PatchParseFailed { message: String },

    #[error("Patch validation failed: {message}")]
    PatchValidationFailed { message: String },

    #[error("Patch application failed: {message}")]
    PatchApplicationFailed { message: String },

    #[error("File not found: {path}")]
    FileNotFound { path: FilePath },

    #[error("File content mismatch: {path}")]
    ContentMismatch { path: FilePath },

    #[error("Syntax error in {path}: {message}")]
    SyntaxError { path: FilePath, message: String },

    // Build errors
    #[error("Build failed with {error_count} errors")]
    BuildFailed { error_count: usize },

    #[error("Build system not detected")]
    BuildSystemNotDetected,

    #[error("Build command failed: {command}")]
    BuildCommandFailed { command: String },

    // Git errors
    #[error("Git error: {0}")]
    Git(String),

    #[error("Not a git repository: {path}")]
    NotGitRepository { path: ProjectPath },

    // Memory errors
    #[error("Session not found: {session_id}")]
    SessionNotFound { session_id: String },

    #[error("Memory storage error: {0}")]
    MemoryStorage(String),

    // Indexer errors
    #[error("Indexing failed for {path}: {message}")]
    IndexingFailed { path: FilePath, message: String },

    // Terminal errors
    #[error("Process failed with exit code {code}")]
    ProcessFailed { code: i32 },

    #[error("Process not found: {name}")]
    ProcessNotFound { name: String },

    // Plugin errors
    #[error("Plugin error: {0}")]
    Plugin(String),

    #[error("Plugin not found: {name}")]
    PluginNotFound { name: String },
}

pub type Result<T> = std::result::Result<T, LlamaDevError>;

pub trait ErrorContext<T> {
    fn context(self, msg: impl Into<String>) -> Result<T>;
}

impl<T> ErrorContext<T> for std::result::Result<T, std::io::Error> {
    fn context(self, msg: impl Into<String>) -> Result<T> {
        self.map_err(|e| LlamaDevError::Internal(format!("{}: {}", msg.into(), e)))
    }
}

impl<T> ErrorContext<T> for std::result::Result<T, serde_json::Error> {
    fn context(self, _msg: impl Into<String>) -> Result<T> {
        self.map_err(LlamaDevError::Json)
    }
}

impl LlamaDevError {
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            LlamaDevError::Timeout { .. }
                | LlamaDevError::ConnectionFailed { .. }
                | LlamaDevError::RequestFailed { .. }
                | LlamaDevError::BuildFailed { .. }
                | LlamaDevError::ProcessFailed { .. }
        )
    }

    pub fn should_retry(&self) -> bool {
        matches!(
            self,
            LlamaDevError::Timeout { .. }
                | LlamaDevError::ConnectionFailed { .. }
                | LlamaDevError::RequestFailed { .. }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_conversion() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "not found");
        let error: LlamaDevError = io_error.into();
        assert!(matches!(error, LlamaDevError::Io(_)));
    }

    #[test]
    fn test_recoverable_errors() {
        let timeout = LlamaDevError::Timeout { ms: 5000 };
        assert!(timeout.is_recoverable());
        assert!(timeout.should_retry());

        let not_found = LlamaDevError::FileNotFound {
            path: FilePath::new("test.rs"),
        };
        assert!(!not_found.is_recoverable());
        assert!(!not_found.should_retry());
    }

    #[test]
    fn test_error_messages() {
        let error = LlamaDevError::BuildFailed { error_count: 5 };
        assert_eq!(error.to_string(), "Build failed with 5 errors");
    }
}
