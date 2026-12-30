pub mod session;

use llamadev_common::traits::{FileContext, MessageRole, PromptMode, PromptRequest};
use llamadev_common::types::TokenCount;
use llamadev_connector::client::{ConnectorConfig, LlamaClient};
use llamadev_context::gatherer::{ContextGatherer, GatherConfig, GatheredContext};
use llamadev_prompt::SimplePromptBuilder;
use llamadev_workspace::Workspace;
use session::SessionManager;

pub struct ChatSession {
    prompt_builder: SimplePromptBuilder,
    client: LlamaClient,
    mode: PromptMode,
    session: SessionManager,
}

impl ChatSession {
    pub fn new(
        connector_config: ConnectorConfig,
        max_context_tokens: usize,
    ) -> anyhow::Result<Self> {
        let prompt_builder = SimplePromptBuilder::new(max_context_tokens);
        let client = LlamaClient::new(connector_config)?;
        Ok(Self {
            prompt_builder,
            client,
            mode: PromptMode::Chat,
            session: SessionManager::new(),
        })
    }

    pub fn with_mode(mut self, mode: PromptMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn session(&self) -> &SessionManager {
        &self.session
    }

    pub fn session_mut(&mut self) -> &mut SessionManager {
        &mut self.session
    }

    pub fn prepare_context(
        &self,
        workspace: &Workspace,
        config: &GatherConfig,
    ) -> anyhow::Result<GatheredContext> {
        ContextGatherer::gather(workspace, config)
    }

    pub async fn send_message(
        &mut self,
        user_message: &str,
        files: Vec<FileContext>,
    ) -> anyhow::Result<String> {
        // Truncate user message to avoid OOM
        let msg = if user_message.len() > 50_000 {
            &user_message[..50_000]
        } else {
            user_message
        };
        self.session.add_message(MessageRole::User, msg);

        let history = self.session.history().to_vec();

        let request = PromptRequest {
            mode: self.mode.clone(),
            user_message: msg.to_string(),
            context: llamadev_common::traits::ContextResponse {
                files,
                total_tokens: TokenCount::new(0),
                truncated: false,
            },
            history,
            max_tokens: TokenCount::new(4096),
        };

        let prompt_response = self.prompt_builder.build_prompt(&request);

        let messages: Vec<(String, String)> = prompt_response
            .messages
            .into_iter()
            .map(|m| {
                let role = match m.role {
                    MessageRole::System => "system".to_string(),
                    MessageRole::User => "user".to_string(),
                    MessageRole::Assistant => "assistant".to_string(),
                };
                (role, m.content)
            })
            .collect();

        let response = match self.client.complete(messages).await {
            Ok(r) => r,
            Err(e) => {
                // Rollback optimistic user message on failure to keep history consistent
                // Remove last message if it was the user message we just added
                let msgs = self.session.history().to_vec();
                if msgs
                    .last()
                    .map(|m| m.role == MessageRole::User)
                    .unwrap_or(false)
                {
                    // Need mutable access to remove; use session's internal vec via clear+re-add except last
                    let len = self.session.message_count();
                    if len > 0 {
                        // Rebuild without last
                        let history = self.session.history().to_vec();
                        let truncated = history[..history.len() - 1].to_vec();
                        // Hack: clear and re-add
                        let remaining = truncated.clone();
                        // Access via private field through API: clear and re-add
                        self.session.clear();
                        for m in remaining {
                            self.session.add_message(m.role, m.content);
                        }
                    }
                }
                return Err(e);
            }
        };

        self.session.add_message(MessageRole::Assistant, &response);

        Ok(response)
    }

    pub fn send_message_with_context(
        &mut self,
        user_message: &str,
        workspace: &Workspace,
        gather_config: &GatherConfig,
    ) -> anyhow::Result<GatheredContext> {
        let gathered = self.prepare_context(workspace, gather_config)?;

        self.session.add_message(MessageRole::User, user_message);

        let history = self.session.history().to_vec();

        let request = PromptRequest {
            mode: self.mode.clone(),
            user_message: user_message.to_string(),
            context: llamadev_common::traits::ContextResponse {
                files: gathered.files.clone(),
                total_tokens: TokenCount::new(gathered.total_tokens),
                truncated: false,
            },
            history,
            max_tokens: TokenCount::new(4096),
        };

        let _prompt_response = self.prompt_builder.build_prompt(&request);

        Ok(gathered)
    }

    pub async fn ping(&self) -> anyhow::Result<()> {
        self.client.ping().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_chat_session_creation() {
        let config = ConnectorConfig::default();
        let session = ChatSession::new(config, 8000).unwrap();
        assert_eq!(session.mode, PromptMode::Chat);
        assert!(session.session().is_empty());
    }

    #[test]
    fn test_chat_session_with_mode() {
        let config = ConnectorConfig::default();
        let session = ChatSession::new(config, 8000)
            .unwrap()
            .with_mode(PromptMode::Fix);
        assert_eq!(session.mode, PromptMode::Fix);
    }

    #[test]
    fn test_prompt_builder_used() {
        let config = ConnectorConfig::default();
        let session = ChatSession::new(config, 8000).unwrap();

        let request = PromptRequest {
            mode: PromptMode::Chat,
            user_message: "Hello".to_string(),
            context: llamadev_common::traits::ContextResponse {
                files: vec![],
                total_tokens: TokenCount::new(0),
                truncated: false,
            },
            history: vec![],
            max_tokens: TokenCount::new(4096),
        };

        let prompt = session.prompt_builder.build_prompt(&request);
        assert_eq!(prompt.messages.len(), 2);
        assert!(prompt.messages[0].content.contains("LlamaDev"));
    }

    #[test]
    fn test_session_accessible() {
        let config = ConnectorConfig::default();
        let mut session = ChatSession::new(config, 8000).unwrap();
        session.session_mut().add_message(MessageRole::User, "test");
        assert_eq!(session.session().message_count(), 1);
    }

    fn create_test_workspace() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "llamadev_chat_integration_{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("src/main.rs"),
            "fn main() {\n    println!(\"hello\");\n}",
        )
        .unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        )
        .unwrap();
        fs::write(dir.join("README.md"), "# Test Project\n\nA test project.").unwrap();
        fs::write(
            dir.join("config.toml"),
            "[package]\nname = \"test\"\nversion = \"0.1.0\"",
        )
        .unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/config"), "git config").unwrap();
        dir
    }

    #[test]
    fn test_prepare_context_gathers_files() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = ConnectorConfig::default();
        let session = ChatSession::new(config, 8000).unwrap();
        let gather_config = GatherConfig::default();

        let result = session.prepare_context(&workspace, &gather_config).unwrap();

        assert!(
            result.loaded_files >= 3,
            "Should load at least 3 files, got {}",
            result.loaded_files
        );
        assert!(result.total_tokens > 0, "Should have tokens");
        assert!(!result.files.is_empty(), "Should have file contexts");

        for file in &result.files {
            assert!(!file.content.is_empty(), "File content should not be empty");
            assert!(file.path.is_relative(), "Path should be relative");
        }

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_send_message_with_context_no_llm() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = ConnectorConfig::default();
        let mut session = ChatSession::new(config, 8000).unwrap();
        let gather_config = GatherConfig::default();

        let result =
            session.send_message_with_context("Analyze this codebase", &workspace, &gather_config);

        assert!(
            result.is_ok(),
            "send_message_with_context should succeed: {:?}",
            result.err()
        );
        let gathered = result.unwrap();
        assert!(
            gathered.loaded_files >= 3,
            "Should gather files from workspace"
        );
        assert!(gathered.total_tokens > 0, "Should have token count");
        assert!(
            session.session().message_count() >= 1,
            "Session should have message"
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_context_includes_all_source_files() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = ConnectorConfig::default();
        let session = ChatSession::new(config, 8000).unwrap();
        let gather_config = GatherConfig::default();

        let result = session.prepare_context(&workspace, &gather_config).unwrap();

        let file_names: Vec<String> = result
            .files
            .iter()
            .map(|f| f.path.file_name().unwrap_or("").to_string())
            .collect();

        assert!(
            file_names.contains(&"main.rs".to_string()),
            "Should include main.rs"
        );
        assert!(
            file_names.contains(&"lib.rs".to_string()),
            "Should include lib.rs"
        );
        assert!(
            file_names.contains(&"README.md".to_string()),
            "Should include README.md"
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_context_respects_budget_limit() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = ConnectorConfig::default();
        let session = ChatSession::new(config, 8000).unwrap();
        let gather_config = GatherConfig {
            budget: llamadev_context::budget::ContextBudget {
                max_files: 2,
                max_total_bytes: 1000,
            },
            ..Default::default()
        };

        let result = session.prepare_context(&workspace, &gather_config).unwrap();

        assert!(
            result.loaded_files <= 2,
            "Budget should limit files to 2, got {}",
            result.loaded_files
        );

        fs::remove_dir_all(&dir).unwrap();
    }
}
