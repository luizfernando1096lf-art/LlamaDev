use std::path::PathBuf;
use std::time::{Duration, Instant};

use llamadev_planner::{Plan, PlanTask, TaskId};

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone)]
pub struct ExecutionStep {
    pub step_index: usize,
    pub step_text: String,
    pub success: bool,
    pub duration: Duration,
    pub details: String,
}

#[derive(Debug, Clone)]
pub struct TaskExecution {
    pub task_id: TaskId,
    pub objective: String,
    pub steps: Vec<ExecutionStep>,
    pub success: bool,
    pub total_duration: Duration,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ExecutionResult {
    pub plan_id: String,
    pub task_executions: Vec<TaskExecution>,
    pub success: bool,
    pub total_duration: Duration,
    pub completed_tasks: usize,
    pub failed_tasks: usize,
    pub failed_task_id: Option<TaskId>,
    pub failed_step: Option<String>,
}

// ============================================================================
// ExecutorConfig
// ============================================================================

pub struct ExecutorConfig {
    pub workspace_path: PathBuf,
}

impl ExecutorConfig {
    pub fn new(workspace_path: PathBuf) -> Self {
        Self { workspace_path }
    }
}

// ============================================================================
// SimpleExecutor
// ============================================================================

pub struct SimpleExecutor {
    config: ExecutorConfig,
}

impl SimpleExecutor {
    pub fn new(config: ExecutorConfig) -> Self {
        Self { config }
    }

    pub fn execute(&self, plan: &Plan) -> ExecutionResult {
        let total_start = Instant::now();

        tracing::info!("========================================");
        tracing::info!("EXECUTOR: Starting execution");
        tracing::info!("  Plan ID:     {}", plan.id.0);
        tracing::info!("  Objective:   '{}'", plan.objective_text);
        tracing::info!("  Tasks:       {}", plan.tasks.len());
        tracing::info!("  Workspace:   {}", self.config.workspace_path.display());
        tracing::info!("========================================");

        let mut task_executions: Vec<TaskExecution> = Vec::new();
        let mut overall_success = true;
        let mut failed_task_id: Option<TaskId> = None;
        let mut failed_step: Option<String> = None;

        for task in &plan.tasks {
            if !overall_success {
                let skipped = TaskExecution {
                    task_id: task.id.clone(),
                    objective: task.objective.clone(),
                    steps: vec![],
                    success: false,
                    total_duration: Duration::ZERO,
                    error: Some("Skipped — previous task failed".to_string()),
                };
                task_executions.push(skipped);
                continue;
            }

            tracing::info!("--- Task: '{}' ---", task.objective);

            let task_result = self.execute_task(task);

            if !task_result.success {
                overall_success = false;
                failed_task_id = Some(task.id.clone());
                failed_step = task_result.error.clone();
                tracing::error!(
                    "EXECUTOR: Task '{}' FAILED: {}",
                    task.objective,
                    task_result.error.as_deref().unwrap_or("unknown")
                );
            } else {
                tracing::info!(
                    "EXECUTOR: Task '{}' completed OK ({} steps, {}ms)",
                    task.objective,
                    task_result.steps.len(),
                    task_result.total_duration.as_millis()
                );
            }

            task_executions.push(task_result);
        }

        let total_duration = total_start.elapsed();
        let completed = task_executions.iter().filter(|t| t.success).count();
        let failed = task_executions
            .iter()
            .filter(|t| {
                !t.success
                    && t.error.is_some()
                    && !t.error.as_deref().unwrap_or("").starts_with("Skipped")
            })
            .count();

        tracing::info!("========================================");
        tracing::info!("EXECUTOR: Execution finished");
        tracing::info!("  Success:       {}", overall_success);
        tracing::info!("  Completed:     {}/{}", completed, plan.tasks.len());
        tracing::info!("  Failed:        {}", failed);
        tracing::info!("  Total time:    {}ms", total_duration.as_millis());
        tracing::info!("========================================");

        ExecutionResult {
            plan_id: plan.id.0.clone(),
            task_executions,
            success: overall_success,
            total_duration,
            completed_tasks: completed,
            failed_tasks: failed,
            failed_task_id,
            failed_step,
        }
    }

    fn execute_task(&self, task: &PlanTask) -> TaskExecution {
        let start = Instant::now();
        let mut steps: Vec<ExecutionStep> = Vec::new();

        for (i, step_text) in task.steps.iter().enumerate() {
            let step_start = Instant::now();
            tracing::info!("  [Step {}/{}] {}", i + 1, task.steps.len(), step_text);

            let validation = self.validate_step(step_text, task);
            let step_duration = step_start.elapsed();

            let step_result = ExecutionStep {
                step_index: i,
                step_text: step_text.clone(),
                success: validation.is_ok(),
                duration: step_duration,
                details: match &validation {
                    Ok(detail) => detail.clone(),
                    Err(e) => e.clone(),
                },
            };

            if validation.is_ok() {
                tracing::info!("    OK — {}", step_result.details);
            } else {
                tracing::error!("    FAILED — {}", step_result.details);
            }

            steps.push(step_result);

            if let Err(error_msg) = validation {
                return TaskExecution {
                    task_id: task.id.clone(),
                    objective: task.objective.clone(),
                    steps,
                    success: false,
                    total_duration: start.elapsed(),
                    error: Some(error_msg),
                };
            }
        }

        TaskExecution {
            task_id: task.id.clone(),
            objective: task.objective.clone(),
            steps,
            success: true,
            total_duration: start.elapsed(),
            error: None,
        }
    }

    fn validate_step(&self, step_text: &str, task: &PlanTask) -> Result<String, String> {
        let lower = step_text.to_lowercase();

        // Validation rule 1: If step mentions deleting/removing a file, the file must exist
        if lower.contains("delete") || lower.contains("remove") {
            let words: Vec<&str> = step_text.split_whitespace().collect();
            let mut found_target = false;
            for word in &words {
                let has_valid_ext = word.ends_with(".rs")
                    || word.ends_with(".py")
                    || word.ends_with(".ts")
                    || word.ends_with(".toml")
                    || word.ends_with(".md")
                    || word.ends_with(".json");
                let has_path_sep = word.contains('/');
                if has_valid_ext && (has_path_sep || !word.starts_with('-')) {
                    // Validate no traversal
                    if word.contains("..") || word.starts_with('/') || word.starts_with('\\') {
                        return Err(format!(
                            "Step '{}' failed: file '{}' contains traversal and is rejected",
                            step_text, word
                        ));
                    }
                    found_target = true;
                    let file_path = self.config.workspace_path.join(word);
                    // Validate within workspace
                    if let Ok(canonical) = file_path.canonicalize()
                        && let Ok(root) = self.config.workspace_path.canonicalize()
                        && !canonical.starts_with(root)
                    {
                        return Err(format!(
                            "Step '{}' failed: file '{}' outside workspace",
                            step_text, word
                        ));
                    }
                    if !file_path.exists() {
                        return Err(format!(
                            "Step '{}' failed: file '{}' does not exist — cannot delete/remove",
                            step_text, word
                        ));
                    }
                    tracing::info!("    Validation: File {} exists — can be removed", word);
                }
            }
            if found_target {
                return Ok(format!(
                    "Step '{}' validated — deletion target exists",
                    step_text
                ));
            }
            // No valid file target found — do not auto-approve deletion, fall through to other checks
        }

        // Validation rule 2: If step mentions creating a file, check if it already exists
        if lower.contains("create")
            && (lower.contains("file")
                || lower.contains("src/")
                || lower.contains(".rs")
                || lower.contains(".py")
                || lower.contains(".ts"))
        {
            for expected_file in &task.expected_files {
                let full_path = self.config.workspace_path.join(expected_file);
                if full_path.exists() {
                    tracing::info!(
                        "    Validation: File {} already exists",
                        expected_file.display()
                    );
                }
            }
            return Ok(format!(
                "Step '{}' validated — file creation acknowledged",
                step_text
            ));
        }

        // Validation rule 3: If step mentions a specific file, check it exists
        if lower.contains("src/")
            || lower.contains(".rs")
            || lower.contains(".py")
            || lower.contains(".ts")
            || lower.contains(".toml")
            || lower.contains("readme")
        {
            let words: Vec<&str> = step_text.split_whitespace().collect();
            for word in &words {
                if word.contains('/')
                    && (word.ends_with(".rs")
                        || word.ends_with(".py")
                        || word.ends_with(".ts")
                        || word.ends_with(".toml")
                        || word.ends_with(".md"))
                {
                    let file_path = self.config.workspace_path.join(word);
                    if file_path.exists() {
                        tracing::info!("    Validation: File {} exists", word);
                    } else {
                        tracing::info!(
                            "    Validation: File {} does not exist yet (expected for creation)",
                            word
                        );
                    }
                }
            }
        }

        // Validation rule 4: If step mentions "test", validate test directory
        if lower.contains("test") {
            let test_dirs = ["tests", "test", "__tests__"];
            let has_test_dir = test_dirs
                .iter()
                .any(|d| self.config.workspace_path.join(d).exists());
            if has_test_dir {
                tracing::info!("    Validation: Test directory exists");
            } else {
                tracing::info!(
                    "    Validation: No test directory found (will be created if needed)"
                );
            }
        }

        // Validation rule 5: If step mentions "build" or "compile", validate build system
        if lower.contains("build") || lower.contains("compile") {
            let build_files = [
                "Cargo.toml",
                "package.json",
                "pyproject.toml",
                "Makefile",
                "CMakeLists.txt",
            ];
            let has_build = build_files
                .iter()
                .any(|f| self.config.workspace_path.join(f).exists());
            if has_build {
                tracing::info!("    Validation: Build system detected");
            } else {
                tracing::info!("    Validation: No build system found");
            }
        }

        // Validation rule 6: If step mentions "config", check config files
        if lower.contains("config") || lower.contains("configuration") {
            let config_files = [
                "Cargo.toml",
                "package.json",
                "config.toml",
                ".env",
                "settings.json",
            ];
            let has_config = config_files
                .iter()
                .any(|f| self.config.workspace_path.join(f).exists());
            if has_config {
                tracing::info!("    Validation: Config files found");
            }
        }

        Ok(format!("Step '{}' passed validation", step_text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use llamadev_planner::{Estimate, ObjectiveId, Plan, PlanId, Priority, TaskStatus};
    use std::fs;
    use uuid::Uuid;

    fn test_workspace() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("llamadev_executor_test_{}", Uuid::new_v4()));
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("src/main.rs"),
            "fn main() {\n    println!(\"hello\");\n}",
        )
        .unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"test\"\nedition = \"2021\"",
        )
        .unwrap();
        dir
    }

    fn test_plan(_workspace: &std::path::Path) -> Plan {
        Plan {
            id: PlanId::new(),
            objective_id: ObjectiveId::new(),
            objective_text: "Test plan".to_string(),
            tasks: vec![
                PlanTask {
                    id: TaskId::new(),
                    objective: "First task".to_string(),
                    steps: vec![
                        "Analyze requirements".to_string(),
                        "Create src/module.rs".to_string(),
                    ],
                    expected_files: vec![PathBuf::from("src/module.rs")],
                    expected_result: "Module created".to_string(),
                    dependencies: vec![],
                    priority: Priority::Medium,
                    status: TaskStatus::Pending,
                    estimate: Estimate::new(5, 0, 3, 2, 5),
                },
                PlanTask {
                    id: TaskId::new(),
                    objective: "Second task".to_string(),
                    steps: vec!["Run tests".to_string(), "Verify output".to_string()],
                    expected_files: vec![],
                    expected_result: "Tests pass".to_string(),
                    dependencies: vec![],
                    priority: Priority::Medium,
                    status: TaskStatus::Pending,
                    estimate: Estimate::new(4, 0, 2, 3, 4),
                },
            ],
            created_at: chrono::Utc::now().to_rfc3339(),
            total_effort: Duration::from_secs(60),
        }
    }

    #[test]
    fn test_execution_step_creation() {
        let step = ExecutionStep {
            step_index: 0,
            step_text: "Test step".to_string(),
            success: true,
            duration: Duration::from_millis(100),
            details: "OK".to_string(),
        };
        assert!(step.success);
        assert_eq!(step.step_index, 0);
    }

    #[test]
    fn test_task_execution_success() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);
        let plan = test_plan(&dir);

        let result = executor.execute(&plan);
        assert!(result.success);
        assert_eq!(result.task_executions.len(), 2);
        assert!(result.task_executions[0].success);
        assert!(result.task_executions[1].success);
        assert_eq!(result.completed_tasks, 2);
        assert_eq!(result.failed_tasks, 0);
        assert!(result.failed_task_id.is_none());
        assert!(result.failed_step.is_none());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_task_execution_with_all_steps_passing() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = Plan {
            id: PlanId::new(),
            objective_id: ObjectiveId::new(),
            objective_text: "Simple plan".to_string(),
            tasks: vec![PlanTask {
                id: TaskId::new(),
                objective: "Analyze project".to_string(),
                steps: vec![
                    "Analyze requirements".to_string(),
                    "Check src/main.rs".to_string(),
                ],
                expected_files: vec![PathBuf::from("src/main.rs")],
                expected_result: "Analysis complete".to_string(),
                dependencies: vec![],
                priority: Priority::High,
                status: TaskStatus::Pending,
                estimate: Estimate::new(3, 0, 2, 1, 3),
            }],
            created_at: chrono::Utc::now().to_rfc3339(),
            total_effort: Duration::from_secs(30),
        };

        let result = executor.execute(&plan);
        assert!(result.success);
        assert_eq!(result.task_executions.len(), 1);
        assert!(result.task_executions[0].success);
        assert_eq!(result.task_executions[0].steps.len(), 2);
        assert!(result.task_executions[0].steps.iter().all(|s| s.success));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_task_execution_stops_on_failure() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = Plan {
            id: PlanId::new(),
            objective_id: ObjectiveId::new(),
            objective_text: "Plan with failing step".to_string(),
            tasks: vec![PlanTask {
                id: TaskId::new(),
                objective: "Failing task".to_string(),
                steps: vec![
                    "Analyze requirements".to_string(),
                    "Delete important_file.rs".to_string(),
                    "Verify result".to_string(),
                ],
                expected_files: vec![PathBuf::from("important_file.rs")],
                expected_result: "Task complete".to_string(),
                dependencies: vec![],
                priority: Priority::High,
                status: TaskStatus::Pending,
                estimate: Estimate::new(5, 0, 3, 8, 5),
            }],
            created_at: chrono::Utc::now().to_rfc3339(),
            total_effort: Duration::from_secs(30),
        };

        let result = executor.execute(&plan);
        assert!(!result.success);
        assert_eq!(result.task_executions.len(), 1);
        assert!(!result.task_executions[0].success);
        assert!(result.task_executions[0].error.is_some());
        assert_eq!(result.task_executions[0].steps.len(), 2);
        assert!(result.task_executions[0].steps[0].success);
        assert!(!result.task_executions[0].steps[1].success);
        assert!(result.failed_task_id.is_some());
        assert!(result.failed_step.is_some());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_execution_skips_later_tasks_on_failure() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = Plan {
            id: PlanId::new(),
            objective_id: ObjectiveId::new(),
            objective_text: "Multi-task plan".to_string(),
            tasks: vec![
                PlanTask {
                    id: TaskId::new(),
                    objective: "Failing task".to_string(),
                    steps: vec!["Delete critical.rs".to_string()],
                    expected_files: vec![PathBuf::from("critical.rs")],
                    expected_result: "Done".to_string(),
                    dependencies: vec![],
                    priority: Priority::High,
                    status: TaskStatus::Pending,
                    estimate: Estimate::new(5, 0, 3, 8, 5),
                },
                PlanTask {
                    id: TaskId::new(),
                    objective: "Later task".to_string(),
                    steps: vec!["Run analysis".to_string()],
                    expected_files: vec![],
                    expected_result: "Done".to_string(),
                    dependencies: vec![],
                    priority: Priority::Medium,
                    status: TaskStatus::Pending,
                    estimate: Estimate::new(3, 0, 2, 2, 3),
                },
            ],
            created_at: chrono::Utc::now().to_rfc3339(),
            total_effort: Duration::from_secs(30),
        };

        let result = executor.execute(&plan);
        assert!(!result.success);
        assert_eq!(result.task_executions.len(), 2);
        assert!(!result.task_executions[0].success);
        assert_eq!(result.task_executions[0].steps.len(), 1);
        // Second task should be skipped
        assert!(!result.task_executions[1].success);
        assert!(
            result.task_executions[1]
                .error
                .as_deref()
                .unwrap_or("")
                .contains("Skipped")
        );
        assert_eq!(result.task_executions[1].steps.len(), 0);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_execution_duration_nonzero() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);
        let plan = test_plan(&dir);

        let result = executor.execute(&plan);
        assert!(result.total_duration > Duration::ZERO);
        for task_exec in &result.task_executions {
            for step in &task_exec.steps {
                assert!(step.duration >= Duration::ZERO);
            }
        }

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_execution_plan_id_preserved() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);
        let plan = test_plan(&dir);
        let plan_id = plan.id.0.clone();

        let result = executor.execute(&plan);
        assert_eq!(result.plan_id, plan_id);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_execution_empty_plan() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = Plan {
            id: PlanId::new(),
            objective_id: ObjectiveId::new(),
            objective_text: "Empty plan".to_string(),
            tasks: vec![],
            created_at: chrono::Utc::now().to_rfc3339(),
            total_effort: Duration::ZERO,
        };

        let result = executor.execute(&plan);
        assert!(result.success);
        assert_eq!(result.task_executions.len(), 0);
        assert_eq!(result.completed_tasks, 0);
        assert_eq!(result.failed_tasks, 0);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_step_create_file() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = test_plan(&dir);
        let task = &plan.tasks[0];

        let result = executor.validate_step("Create src/module.rs", task);
        assert!(result.is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_step_check_existing_file() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = test_plan(&dir);
        let task = &plan.tasks[0];

        let result = executor.validate_step("Check src/main.rs", task);
        assert!(result.is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_step_test() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = test_plan(&dir);
        let task = &plan.tasks[0];

        let result = executor.validate_step("Run unit tests", task);
        assert!(result.is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_step_build() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = test_plan(&dir);
        let task = &plan.tasks[0];

        let result = executor.validate_step("Build the project", task);
        assert!(result.is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_step_remove() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = test_plan(&dir);
        let task = &plan.tasks[0];

        let result = executor.validate_step("Remove old code", task);
        assert!(result.is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_step_config() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = test_plan(&dir);
        let task = &plan.tasks[0];

        let result = executor.validate_step("Update config files", task);
        assert!(result.is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_step_generic() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);

        let plan = test_plan(&dir);
        let task = &plan.tasks[0];

        let result = executor.validate_step("Do something amazing", task);
        assert!(result.is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_execution_result_display_fields() {
        let dir = test_workspace();
        let config = ExecutorConfig::new(dir.clone());
        let executor = SimpleExecutor::new(config);
        let plan = test_plan(&dir);

        let result = executor.execute(&plan);
        assert!(!result.plan_id.is_empty());
        assert!(result.total_duration > Duration::ZERO);
        assert_eq!(result.completed_tasks + result.failed_tasks, 2);

        fs::remove_dir_all(&dir).unwrap();
    }
}
