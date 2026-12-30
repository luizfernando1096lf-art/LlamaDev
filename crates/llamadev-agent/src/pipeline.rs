use llamadev_build::BuildResult;
use llamadev_common::debug::DebugSink;
use llamadev_common::traits::PromptMode;
use llamadev_connector::client::ConnectorConfig;
use llamadev_orchestrator::{
    Orchestrator, OrchestratorConfig, OrchestratorRequest, OrchestratorResult,
};
use llamadev_patch::applicator::ApplyResult;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug)]
pub struct PipelineRequest {
    pub task: String,
    pub workspace_path: PathBuf,
    pub build_command: Option<String>,
    pub mode: PromptMode,
    pub mock_response: Option<String>,
}

#[derive(Debug)]
pub struct PipelineResult {
    pub llm_response: String,
    pub patches_parsed: usize,
    pub patches_applied: Vec<ApplyResult>,
    pub build: Option<BuildResult>,
    pub context_files: usize,
}

pub struct Pipeline {
    connector_config: ConnectorConfig,
    max_context_tokens: usize,
    debug_sink: Option<Arc<dyn DebugSink>>,
}

impl Pipeline {
    pub fn new(connector_config: ConnectorConfig, max_context_tokens: usize) -> Self {
        Self {
            connector_config,
            max_context_tokens,
            debug_sink: None,
        }
    }

    pub fn with_debug_sink(
        connector_config: ConnectorConfig,
        max_context_tokens: usize,
        sink: Arc<dyn DebugSink>,
    ) -> Self {
        Self {
            connector_config,
            max_context_tokens,
            debug_sink: Some(sink),
        }
    }

    pub async fn run(&self, request: &PipelineRequest) -> anyhow::Result<PipelineResult> {
        tracing::info!("Pipeline started: task='{}'", request.task);

        let config = OrchestratorConfig {
            connector_config: self.connector_config.clone(),
            max_context_tokens: self.max_context_tokens,
            build_command: request.build_command.clone(),
            mode: request.mode.clone(),
            mock_response: request.mock_response.clone(),
            permission_log_path: Some(request.workspace_path.join(".llamadev/permissions.log")),
            debug_enabled: self.debug_sink.is_some(),
        };

        let orchestrator = if let Some(sink) = &self.debug_sink {
            Orchestrator::with_debug_sink(config, sink.clone())
        } else {
            Orchestrator::new(config)
        };
        let orch_request = OrchestratorRequest {
            message: request.task.clone(),
            workspace_path: request.workspace_path.clone(),
        };

        let orch_result: OrchestratorResult = orchestrator.execute(orch_request).await?;

        let patches_parsed = orch_result
            .patches_applied
            .iter()
            .filter(|r| r.success)
            .count();

        tracing::info!(
            "Pipeline completed: {} patches applied, build={}",
            patches_parsed,
            orch_result.build.as_ref().map_or("skipped", |b| {
                if b.exit_code == 0 {
                    "success"
                } else {
                    "failed"
                }
            })
        );

        Ok(PipelineResult {
            llm_response: String::new(),
            patches_parsed,
            patches_applied: orch_result.patches_applied,
            build: orch_result.build,
            context_files: orch_result.context_files,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_workspace() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("llamadev_pipeline_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("src/main.rs"),
            "fn main() {\n    println!(\"hello\");\n}",
        )
        .unwrap();
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"test\"").unwrap();
        dir
    }

    #[test]
    fn test_workspace_opens_and_lists() {
        let dir = test_workspace();
        let ws = llamadev_workspace::Workspace::open(&dir).unwrap();
        let files = ws.list_files().unwrap();
        assert!(files.len() >= 2);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"main.rs".to_string()));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_selector_filters() {
        let selector = llamadev_context::selector::FileSelector::new(
            llamadev_context::selector::SelectorConfig::default(),
        );
        let files = vec![
            "src/main.rs".to_string(),
            "src/test.o".to_string(),
            ".git/config".to_string(),
        ];
        let result = selector.select(files);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], "src/main.rs");
    }

    #[test]
    fn test_budget_applies() {
        let files = vec![
            llamadev_context::budget::FileWithSize::new("a.rs".to_string(), 100),
            llamadev_context::budget::FileWithSize::new("b.rs".to_string(), 200),
            llamadev_context::budget::FileWithSize::new("c.rs".to_string(), 300),
        ];
        let budget = llamadev_context::budget::ContextBudget {
            max_files: 2,
            max_total_bytes: 250,
        };
        let result = llamadev_context::budget::apply_budget(files, &budget);
        assert!(result.len() <= 2);
    }

    #[test]
    fn test_prompt_builder_works() {
        use llamadev_common::traits::*;
        use llamadev_common::types::*;

        let builder = llamadev_prompt::SimplePromptBuilder::new(8000);
        let request = PromptRequest {
            mode: PromptMode::Code,
            user_message: "Fix the bug".to_string(),
            context: ContextResponse {
                files: vec![FileContext {
                    path: FilePath::new("src/main.rs"),
                    content: FileContent::new("fn main() {}"),
                    relevance_score: 1.0,
                    token_count: TokenCount::new(2),
                }],
                total_tokens: TokenCount::new(2),
                truncated: false,
            },
            history: vec![],
            max_tokens: TokenCount::new(8000),
        };
        let response = builder.build_prompt(&request);
        assert_eq!(response.messages.len(), 2);
        assert!(response.messages[0].content.contains("LlamaDev"));
    }

    #[test]
    fn test_patch_parse_empty_response() {
        let patches =
            llamadev_patch::parser::PatchParser::parse("Just a plain response with no code blocks");
        assert_eq!(patches.len(), 0);
    }

    #[test]
    fn test_patch_parse_with_patch() {
        let response = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("hello");
+    println!("world");
 }
```"#;
        let patches = llamadev_patch::parser::PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].file_path, "src/main.rs");
    }

    #[tokio::test]
    async fn test_build_runner_in_pipeline_context() {
        let result = llamadev_build::BuildRunner::run(&llamadev_build::BuildRequest {
            command: "cmd".to_string(),
            args: vec!["/C".to_string(), "echo pipeline_build".to_string()],
            working_directory: None,
        })
        .await
        .unwrap();
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.contains("pipeline_build"));
    }

    #[test]
    fn test_full_context_flow_without_llm() {
        let dir = test_workspace();
        let ws = llamadev_workspace::Workspace::open(&dir).unwrap();

        let all_files = ws.list_files().unwrap();
        let selector = llamadev_context::selector::FileSelector::new(
            llamadev_context::selector::SelectorConfig::default(),
        );
        let selected: Vec<String> = all_files
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        let filtered = selector.select(selected);

        let budget = llamadev_context::budget::ContextBudget::default();
        let with_sizes: Vec<llamadev_context::budget::FileWithSize> = filtered
            .iter()
            .map(|p| {
                let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                llamadev_context::budget::FileWithSize::new(p.clone(), size)
            })
            .collect();
        let budgeted = llamadev_context::budget::apply_budget(with_sizes, &budget);

        let mut file_contexts: Vec<llamadev_common::traits::FileContext> = Vec::new();
        for f in &budgeted {
            if let Ok(content) = ws.read_file(&f.path) {
                let tokens = llamadev_common::types::TokenCount::new(content.len() / 4);
                file_contexts.push(llamadev_common::traits::FileContext {
                    path: llamadev_common::types::FilePath::new(&f.path),
                    content: llamadev_common::types::FileContent::new(content),
                    relevance_score: 1.0,
                    token_count: tokens,
                });
            }
        }

        let builder = llamadev_prompt::SimplePromptBuilder::new(8000);
        let prompt_request = llamadev_common::traits::PromptRequest {
            mode: PromptMode::Code,
            user_message: "Add error handling".to_string(),
            context: llamadev_common::traits::ContextResponse {
                files: file_contexts,
                total_tokens: llamadev_common::types::TokenCount::new(0),
                truncated: false,
            },
            history: vec![],
            max_tokens: llamadev_common::types::TokenCount::new(8000),
        };
        let prompt_response = builder.build_prompt(&prompt_request);

        assert_eq!(prompt_response.messages.len(), 2);
        assert!(
            prompt_response.messages[1]
                .content
                .contains("Add error handling")
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn test_pipeline_delegates_to_orchestrator() {
        let dir = test_workspace();
        let mock = r#"```patch
--- /dev/null
+++ b/HelloWorld.txt
@@ -0,0 +1 @@
+Hello from pipeline!
```"#;
        let config = ConnectorConfig::default();
        let pipeline = Pipeline::new(config, 8000);
        let request = PipelineRequest {
            task: "Create HelloWorld.txt".to_string(),
            workspace_path: dir.clone(),
            build_command: None,
            mode: PromptMode::Code,
            mock_response: Some(mock.to_string()),
        };

        let result = pipeline.run(&request).await.unwrap();
        assert!(result.patches_applied.iter().any(|r| r.success));
        assert!(dir.join("HelloWorld.txt").exists());
        let content = fs::read_to_string(dir.join("HelloWorld.txt")).unwrap();
        assert!(content.contains("Hello from pipeline!"));

        fs::remove_dir_all(&dir).unwrap();
    }
}
