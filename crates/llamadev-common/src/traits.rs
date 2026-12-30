use crate::config::AppConfig;
use crate::error::Result;
use crate::events::Event;
use crate::types::{FileContent, FilePath, ProjectPath, TokenCount};
use async_trait::async_trait;

// ============================================================================
// Workspace Traits
// ============================================================================

#[async_trait]
pub trait Workspace: Send + Sync {
    async fn read_file(&self, path: &FilePath) -> Result<FileContent>;
    async fn write_file(&self, path: &FilePath, content: &FileContent) -> Result<()>;
    async fn delete_file(&self, path: &FilePath) -> Result<()>;
    async fn file_exists(&self, path: &FilePath) -> Result<bool>;
    async fn list_files(&self, pattern: &str) -> Result<Vec<FilePath>>;
    fn project_path(&self) -> &ProjectPath;
}

// ============================================================================
// Context Engine Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct ContextRequest {
    pub task: String,
    pub max_tokens: TokenCount,
    pub include_files: Vec<FilePath>,
    pub exclude_files: Vec<FilePath>,
}

#[derive(Debug, Clone)]
pub struct ContextResponse {
    pub files: Vec<FileContext>,
    pub total_tokens: TokenCount,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub struct FileContext {
    pub path: FilePath,
    pub content: FileContent,
    pub relevance_score: f64,
    pub token_count: TokenCount,
}

#[async_trait]
pub trait ContextEngine: Send + Sync {
    async fn build_context(&self, request: &ContextRequest) -> Result<ContextResponse>;
    async fn score_file(&self, path: &FilePath, task: &str) -> Result<f64>;
    fn max_tokens(&self) -> TokenCount;
}

// ============================================================================
// Prompt Builder Traits
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptMode {
    Chat,
    Plan,
    Fix,
    Code,
    Review,
}

#[derive(Debug, Clone)]
pub struct PromptRequest {
    pub mode: PromptMode,
    pub user_message: String,
    pub context: ContextResponse,
    pub history: Vec<Message>,
    pub max_tokens: TokenCount,
}

#[derive(Debug, Clone)]
pub struct PromptResponse {
    pub messages: Vec<Message>,
    pub total_tokens: TokenCount,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageRole {
    System,
    User,
    Assistant,
}

#[async_trait]
pub trait PromptBuilder: Send + Sync {
    async fn build_prompt(&self, request: &PromptRequest) -> Result<PromptResponse>;
    fn system_prompt(&self, mode: &PromptMode) -> String;
}

// ============================================================================
// Connector Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct CompletionRequest {
    pub messages: Vec<Message>,
    pub max_tokens: TokenCount,
    pub temperature: f32,
    pub stream: bool,
}

#[derive(Debug, Clone)]
pub struct CompletionResponse {
    pub content: String,
    pub finish_reason: FinishReason,
    pub usage: TokenUsage,
}

#[derive(Debug, Clone)]
pub struct TokenUsage {
    pub prompt_tokens: TokenCount,
    pub completion_tokens: TokenCount,
    pub total_tokens: TokenCount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishReason {
    Stop,
    Length,
    ContentFilter,
    Error,
}

#[async_trait]
pub trait Connector: Send + Sync {
    async fn complete(&self, request: &CompletionRequest) -> Result<CompletionResponse>;
    async fn complete_stream(
        &self,
        request: &CompletionRequest,
    ) -> Result<tokio::sync::mpsc::Receiver<String>>;
    fn is_available(&self) -> bool;
    fn model_name(&self) -> &str;
}

// ============================================================================
// Patch Engine Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct PatchRequest {
    pub response: CompletionResponse,
    pub current_files: Vec<FileContext>,
}

#[derive(Debug, Clone)]
pub struct PatchResponse {
    pub patches: Vec<Patch>,
    pub applied: bool,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Patch {
    pub file_path: FilePath,
    pub operation: PatchOperation,
    pub search: Option<String>,
    pub replace: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchOperation {
    Create,
    Modify,
    Delete,
}

#[async_trait]
pub trait PatchEngine: Send + Sync {
    async fn parse_patches(&self, response: &CompletionResponse) -> Result<Vec<Patch>>;
    async fn validate_patches(&self, patches: &[Patch]) -> Result<Vec<Patch>>;
    async fn apply_patches(&self, patches: &[Patch]) -> Result<PatchResponse>;
    async fn revert_patches(&self, patches: &[Patch]) -> Result<()>;
}

// ============================================================================
// Build Engine Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct BuildRequest {
    pub project_path: ProjectPath,
    pub command: Option<String>,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone)]
pub struct BuildResponse {
    pub success: bool,
    pub output: String,
    pub errors: Vec<BuildError>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone)]
pub struct BuildError {
    pub file: FilePath,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub message: String,
    pub severity: ErrorSeverity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorSeverity {
    Error,
    Warning,
    Info,
}

#[async_trait]
pub trait BuildEngine: Send + Sync {
    async fn detect_build_command(&self, project_path: &ProjectPath) -> Result<Option<String>>;
    async fn run_build(&self, request: &BuildRequest) -> Result<BuildResponse>;
    async fn parse_errors(&self, output: &str) -> Vec<BuildError>;
}

// ============================================================================
// Git Engine Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct DiffInfo {
    pub file_path: FilePath,
    pub old_content: Option<String>,
    pub new_content: Option<String>,
    pub change_type: ChangeType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeType {
    Added,
    Modified,
    Deleted,
    Renamed,
}

#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub hash: String,
    pub message: String,
    pub author: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait GitEngine: Send + Sync {
    async fn is_repository(&self, path: &ProjectPath) -> Result<bool>;
    async fn get_status(&self, path: &ProjectPath) -> Result<Vec<DiffInfo>>;
    async fn commit(&self, path: &ProjectPath, message: &str) -> Result<String>;
    async fn get_history(&self, path: &ProjectPath, limit: usize) -> Result<Vec<CommitInfo>>;
    async fn create_branch(&self, path: &ProjectPath, name: &str) -> Result<()>;
}

// ============================================================================
// Memory Engine Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct MemoryEntry {
    pub key: String,
    pub value: String,
    pub category: MemoryCategory,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryCategory {
    Session,
    Project,
    Conversation,
    Learning,
}

#[derive(Debug, Clone)]
pub struct ConversationMessage {
    pub role: MessageRole,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait MemoryEngine: Send + Sync {
    async fn store(&self, entry: &MemoryEntry) -> Result<()>;
    async fn retrieve(&self, key: &str) -> Result<Option<MemoryEntry>>;
    async fn list_by_category(&self, category: &MemoryCategory) -> Result<Vec<MemoryEntry>>;
    async fn add_conversation_message(
        &self,
        session_id: &str,
        message: &ConversationMessage,
    ) -> Result<()>;
    async fn get_conversation_history(
        &self,
        session_id: &str,
        limit: usize,
    ) -> Result<Vec<ConversationMessage>>;
}

// ============================================================================
// Terminal Engine Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct ProcessConfig {
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<ProjectPath>,
    pub timeout_ms: Option<u64>,
    pub env: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct ProcessResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u64,
}

#[async_trait]
pub trait TerminalEngine: Send + Sync {
    async fn run_command(&self, config: &ProcessConfig) -> Result<ProcessResult>;
    async fn run_interactive(&self, config: &ProcessConfig) -> Result<()>;
    fn is_command_safe(&self, command: &str) -> bool;
}

// ============================================================================
// Indexer Traits
// ============================================================================

#[derive(Debug, Clone)]
pub struct SymbolInfo {
    pub name: String,
    pub kind: SymbolKind,
    pub file_path: FilePath,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolKind {
    Function,
    Struct,
    Enum,
    Trait,
    Impl,
    Module,
    Variable,
    Constant,
}

#[async_trait]
pub trait Indexer: Send + Sync {
    async fn index_project(&self, path: &ProjectPath) -> Result<Vec<SymbolInfo>>;
    async fn find_symbol(&self, name: &str) -> Result<Vec<SymbolInfo>>;
    async fn get_file_symbols(&self, path: &FilePath) -> Result<Vec<SymbolInfo>>;
}

// ============================================================================
// Plugin Traits
// ============================================================================

#[async_trait]
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    async fn initialize(&self, config: &AppConfig) -> Result<()>;
    async fn on_event(&self, event: &Event) -> Result<()>;
    async fn shutdown(&self) -> Result<()>;
}

#[async_trait]
pub trait PluginRegistry: Send + Sync {
    async fn register_plugin(&self, plugin: Box<dyn Plugin>) -> Result<()>;
    async fn unregister_plugin(&self, name: &str) -> Result<()>;
    async fn get_plugin(&self, name: &str) -> Result<Option<Box<dyn Plugin>>>;
    async fn list_plugins(&self) -> Result<Vec<String>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_mode_variants() {
        let modes = [
            PromptMode::Chat,
            PromptMode::Plan,
            PromptMode::Fix,
            PromptMode::Code,
            PromptMode::Review,
        ];
        assert_eq!(modes.len(), 5);
    }

    #[test]
    fn test_patch_operation_variants() {
        let ops = [
            PatchOperation::Create,
            PatchOperation::Modify,
            PatchOperation::Delete,
        ];
        assert_eq!(ops.len(), 3);
    }
}
