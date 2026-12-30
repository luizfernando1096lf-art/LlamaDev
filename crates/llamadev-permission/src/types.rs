use serde::{Deserialize, Serialize};

/// Categories of sensitive operations that require user authorization.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SensitiveAction {
    /// Install a program or binary on the system.
    InstallProgram,
    /// Install a plugin or extension.
    InstallPlugin,
    /// Execute an arbitrary script file.
    RunScript,
    /// Execute a PowerShell command.
    RunPowerShell,
    /// Execute a CMD/terminal command.
    RunCMD,
    /// Modify system or configuration files outside workspace.
    ModifySystemFiles,
    /// Delete a file or directory.
    DeleteFile,
    /// Move a file or directory to a new location.
    MoveFile,
    /// Rename a directory.
    RenameDirectory,
}

impl std::fmt::Display for SensitiveAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InstallProgram => write!(f, "Install Program"),
            Self::InstallPlugin => write!(f, "Install Plugin"),
            Self::RunScript => write!(f, "Run Script"),
            Self::RunPowerShell => write!(f, "Run PowerShell"),
            Self::RunCMD => write!(f, "Run CMD"),
            Self::ModifySystemFiles => write!(f, "Modify System Files"),
            Self::DeleteFile => write!(f, "Delete File"),
            Self::MoveFile => write!(f, "Move File"),
            Self::RenameDirectory => write!(f, "Rename Directory"),
        }
    }
}

/// Risk level for an operation, displayed to the user in the confirmation dialog.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl std::fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Low => write!(f, "Low"),
            Self::Medium => write!(f, "Medium"),
            Self::High => write!(f, "High"),
            Self::Critical => write!(f, "Critical"),
        }
    }
}

/// A request to perform a sensitive operation.
///
/// The confirmation window must show all of these fields to the user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRequest {
    /// Unique identifier for this request.
    pub id: String,
    /// The category of sensitive action.
    pub action: SensitiveAction,
    /// Human-readable description of what this action does.
    pub description: String,
    /// The reason why this action is being requested.
    pub reason: String,
    /// Impact description (what happens if approved/denied).
    pub impact: String,
    /// Risk level of the operation.
    pub risk_level: RiskLevel,
    /// The exact command that will be executed, if applicable.
    pub command: Option<String>,
    /// The file or directory path involved, if applicable.
    pub path: Option<String>,
}

impl PermissionRequest {
    pub fn new(
        action: SensitiveAction,
        description: impl Into<String>,
        reason: impl Into<String>,
        impact: impl Into<String>,
        risk_level: RiskLevel,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            action,
            description: description.into(),
            reason: reason.into(),
            impact: impact.into(),
            risk_level,
            command: None,
            path: None,
        }
    }

    pub fn with_command(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

/// The user's decision on a permission request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionDecision {
    /// Accept this action once.
    AcceptOnce,
    /// Always accept this action type going forward.
    AcceptAlways,
    /// Cancel — do not perform this action.
    Cancel,
}

/// A recorded decision for audit logging.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionRecord {
    /// The original request that was presented to the user.
    pub request: PermissionRequest,
    /// The user's decision.
    pub decision: PermissionDecision,
    /// Timestamp of when the decision was made (ISO 8601).
    pub timestamp: String,
}

/// Error type for permission operations.
#[derive(Debug, thiserror::Error)]
pub enum PermissionError {
    #[error("Permission denied: {0}")]
    Denied(String),

    #[error("Permission cancelled by user")]
    Cancelled,

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(String),
}

pub type Result<T> = std::result::Result<T, PermissionError>;
