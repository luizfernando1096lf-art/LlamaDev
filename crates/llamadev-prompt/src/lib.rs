pub mod assembler;
pub mod compressor;
pub mod system;
pub mod token_estimator;

use crate::assembler::PromptAssembler;
use crate::compressor::PromptCompressor;
use crate::system::SystemPrompt;
use crate::token_estimator::TokenEstimator;
use async_trait::async_trait;
use llamadev_common::error::Result;
use llamadev_common::traits::{
    Message, MessageRole, PromptBuilder, PromptMode, PromptRequest, PromptResponse,
};

pub struct SimplePromptBuilder {
    max_context_tokens: usize,
    max_history_messages: usize,
}

impl SimplePromptBuilder {
    pub fn new(max_context_tokens: usize) -> Self {
        Self {
            max_context_tokens,
            max_history_messages: 20,
        }
    }

    pub fn with_max_history(mut self, max: usize) -> Self {
        self.max_history_messages = max;
        self
    }

    pub fn build_prompt(&self, request: &PromptRequest) -> PromptResponse {
        let system = SystemPrompt::build(&request.mode);

        let system_tokens = TokenEstimator::estimate(&system);

        let max_context = self.max_context_tokens.saturating_sub(system_tokens);

        let mut context_files: Vec<(String, String)> = request
            .context
            .files
            .iter()
            .map(|fc| (fc.path.to_string(), fc.content.text.clone()))
            .collect();

        context_files = PromptCompressor::compress_context(&context_files, max_context);

        let context_tokens: usize = context_files
            .iter()
            .map(|(_, c)| TokenEstimator::estimate(c))
            .sum();

        let truncated_history = self.truncate_history(&request.history);

        let history: Vec<(String, String)> = truncated_history
            .iter()
            .map(|m| {
                let role = match m.role {
                    MessageRole::System => "System",
                    MessageRole::User => "User",
                    MessageRole::Assistant => "Assistant",
                };
                (role.to_string(), m.content.clone())
            })
            .collect();

        let history_tokens: usize = history
            .iter()
            .map(|(_, c)| TokenEstimator::estimate(c))
            .sum();

        let assembled =
            PromptAssembler::assemble(&system, &context_files, &history, &request.user_message);

        let user_tokens = TokenEstimator::estimate(&request.user_message);
        let total_tokens = system_tokens + context_tokens + history_tokens + user_tokens;
        let truncated = total_tokens > request.max_tokens.as_usize();

        let messages = vec![
            Message {
                role: MessageRole::System,
                content: system,
            },
            Message {
                role: MessageRole::User,
                content: assembled,
            },
        ];

        PromptResponse {
            messages,
            total_tokens: total_tokens.into(),
            truncated,
        }
    }

    fn truncate_history(&self, history: &[Message]) -> Vec<Message> {
        if history.len() <= self.max_history_messages {
            history.to_vec()
        } else {
            let skip = history.len() - self.max_history_messages;
            history[skip..].to_vec()
        }
    }
}

#[async_trait]
impl PromptBuilder for SimplePromptBuilder {
    async fn build_prompt(&self, request: &PromptRequest) -> Result<PromptResponse> {
        Ok(self.build_prompt(request))
    }

    fn system_prompt(&self, mode: &PromptMode) -> String {
        SystemPrompt::build(mode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use llamadev_common::traits::FileContext;
    use llamadev_common::types::{FileContent, FilePath, TokenCount};

    fn make_file_ctx(path: &str, content: &str) -> FileContext {
        FileContext {
            path: FilePath::new(path),
            content: FileContent::new(content),
            relevance_score: 1.0,
            token_count: TokenCount::new(TokenEstimator::estimate(content)),
        }
    }

    fn make_request(
        mode: PromptMode,
        user_message: &str,
        files: Vec<FileContext>,
        max_tokens: usize,
    ) -> PromptRequest {
        PromptRequest {
            mode,
            user_message: user_message.to_string(),
            context: llamadev_common::traits::ContextResponse {
                files,
                total_tokens: TokenCount::new(0),
                truncated: false,
            },
            history: vec![],
            max_tokens: TokenCount::new(max_tokens),
        }
    }

    #[test]
    fn test_build_prompt_minimal() {
        let builder = SimplePromptBuilder::new(8000);
        let request = make_request(PromptMode::Chat, "Hello", vec![], 8000);
        let response = builder.build_prompt(&request);

        assert_eq!(response.messages.len(), 2);
        assert_eq!(response.messages[0].role, MessageRole::System);
        assert_eq!(response.messages[1].role, MessageRole::User);
        assert!(response.messages[0].content.contains("LlamaDev"));
        assert!(!response.truncated);
    }

    #[test]
    fn test_build_prompt_with_files() {
        let builder = SimplePromptBuilder::new(8000);
        let files = vec![
            make_file_ctx("src/main.rs", "fn main() {\n    println!(\"hi\");\n}"),
            make_file_ctx(
                "src/lib.rs",
                "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
            ),
        ];
        let request = make_request(PromptMode::Code, "Refactor main", files, 8000);
        let response = builder.build_prompt(&request);

        assert!(response.messages[1].content.contains("### CONTEXTO ###"));
        assert!(response.messages[1].content.contains("src/main.rs"));
        assert!(response.messages[1].content.contains("src/lib.rs"));
    }

    #[test]
    fn test_build_prompt_with_history() {
        let builder = SimplePromptBuilder::new(8000);
        let mut request = make_request(PromptMode::Chat, "Continue", vec![], 8000);
        request.history = vec![
            Message {
                role: MessageRole::User,
                content: "First message".to_string(),
            },
            Message {
                role: MessageRole::Assistant,
                content: "First response".to_string(),
            },
        ];
        let response = builder.build_prompt(&request);

        assert!(response.messages[1].content.contains("### HISTÓRICO ###"));
        assert!(response.messages[1].content.contains("User: First message"));
        assert!(
            response.messages[1]
                .content
                .contains("Assistant: First response")
        );
    }

    #[test]
    fn test_build_prompt_truncation() {
        let builder = SimplePromptBuilder::new(50);
        let files = vec![make_file_ctx("big.rs", &"x".repeat(2000))];
        let request = make_request(PromptMode::Chat, "Help", files, 50);
        let response = builder.build_prompt(&request);

        assert!(response.truncated);
    }

    #[test]
    fn test_build_prompt_budget_enforced() {
        let builder = SimplePromptBuilder::new(5000);
        let files = vec![
            make_file_ctx("a.rs", &"a".repeat(2000)),
            make_file_ctx("b.rs", &"b".repeat(2000)),
        ];
        let request = make_request(PromptMode::Chat, "Fix", files, 10000);
        let response = builder.build_prompt(&request);

        let has_a = response.messages[1].content.contains("=== a.rs ===");
        let has_b = response.messages[1].content.contains("=== b.rs ===");
        assert!(has_a || has_b, "At least one file should be in context");
    }

    #[test]
    fn test_all_modes_produce_valid_prompts() {
        let builder = SimplePromptBuilder::new(8000);
        let modes = [
            PromptMode::Chat,
            PromptMode::Plan,
            PromptMode::Fix,
            PromptMode::Code,
            PromptMode::Review,
        ];

        for mode in &modes {
            let request = make_request(mode.clone(), "test", vec![], 8000);
            let response = builder.build_prompt(&request);
            assert_eq!(response.messages.len(), 2);
            assert!(response.messages[0].content.contains("LlamaDev"));
        }
    }

    #[test]
    fn test_system_prompt_fn() {
        let builder = SimplePromptBuilder::new(8000);
        let prompt = builder.system_prompt(&PromptMode::Fix);
        assert!(prompt.contains("bug"));
        assert!(prompt.contains("SAFETY"));
    }

    #[test]
    fn test_section_order_in_prompt() {
        let builder = SimplePromptBuilder::new(8000);
        let files = vec![make_file_ctx("a.rs", "code")];
        let request = make_request(PromptMode::Chat, "Do something", files, 8000);
        let response = builder.build_prompt(&request);

        let content = &response.messages[1].content;
        let rules_pos = content.find("### REGRAS ###").unwrap();
        let ctx_pos = content.find("### CONTEXTO ###").unwrap();
        let task_pos = content.find("### TAREFA ###").unwrap();

        assert!(rules_pos < ctx_pos);
        assert!(ctx_pos < task_pos);
    }

    #[test]
    fn test_history_truncation_default() {
        let builder = SimplePromptBuilder::new(8000);
        let mut request = make_request(PromptMode::Chat, "msg", vec![], 8000);

        for i in 0..30 {
            request.history.push(Message {
                role: if i % 2 == 0 {
                    MessageRole::User
                } else {
                    MessageRole::Assistant
                },
                content: format!("message {}", i),
            });
        }

        let response = builder.build_prompt(&request);
        let content = &response.messages[1].content;

        assert!(!content.contains("message 0"));
        assert!(!content.contains("message 9"));
        assert!(content.contains("message 29"));
    }

    #[test]
    fn test_history_truncation_custom_limit() {
        let builder = SimplePromptBuilder::new(8000).with_max_history(4);
        let mut request = make_request(PromptMode::Chat, "msg", vec![], 8000);

        for i in 0..10 {
            request.history.push(Message {
                role: if i % 2 == 0 {
                    MessageRole::User
                } else {
                    MessageRole::Assistant
                },
                content: format!("msg {}", i),
            });
        }

        let response = builder.build_prompt(&request);
        let content = &response.messages[1].content;

        assert!(!content.contains("msg 0"));
        assert!(!content.contains("msg 5"));
        assert!(content.contains("msg 9"));
    }

    #[test]
    fn test_history_within_limit_not_truncated() {
        let builder = SimplePromptBuilder::new(8000).with_max_history(10);
        let mut request = make_request(PromptMode::Chat, "msg", vec![], 8000);

        for i in 0..5 {
            request.history.push(Message {
                role: if i % 2 == 0 {
                    MessageRole::User
                } else {
                    MessageRole::Assistant
                },
                content: format!("msg {}", i),
            });
        }

        let response = builder.build_prompt(&request);
        let content = &response.messages[1].content;

        assert!(content.contains("msg 0"));
        assert!(content.contains("msg 4"));
    }

    #[test]
    fn test_empty_history_no_section() {
        let builder = SimplePromptBuilder::new(8000);
        let request = make_request(PromptMode::Chat, "msg", vec![], 8000);
        let response = builder.build_prompt(&request);

        assert!(!response.messages[1].content.contains("### HISTÓRICO ###"));
    }
}
