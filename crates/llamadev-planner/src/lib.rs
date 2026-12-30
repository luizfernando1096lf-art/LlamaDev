use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use uuid::Uuid;

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ObjectiveId(pub String);

impl ObjectiveId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for ObjectiveId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TaskId(pub String);

impl TaskId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for TaskId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct PlanId(pub String);

impl PlanId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for PlanId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TaskStatus {
    Pending,
    Ready,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "Pending"),
            TaskStatus::Ready => write!(f, "Ready"),
            TaskStatus::Running => write!(f, "Running"),
            TaskStatus::Completed => write!(f, "Completed"),
            TaskStatus::Failed => write!(f, "Failed"),
            TaskStatus::Cancelled => write!(f, "Cancelled"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Priority {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "Low"),
            Priority::Medium => write!(f, "Medium"),
            Priority::High => write!(f, "High"),
            Priority::Critical => write!(f, "Critical"),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Estimate {
    pub complexity: u32,
    pub dependencies: u32,
    pub size: u32,
    pub risk: u32,
    pub urgency: u32,
    pub total_score: f64,
    pub effort_seconds: Duration,
    pub priority: Priority,
}

impl Estimate {
    pub fn new(complexity: u32, dependencies: u32, size: u32, risk: u32, urgency: u32) -> Self {
        let total_score = (complexity as f64 * 0.30)
            + (dependencies as f64 * 0.25)
            + (size as f64 * 0.20)
            + (risk as f64 * 0.15)
            + (urgency as f64 * 0.10);

        let effort_seconds = Duration::from_secs(
            ((complexity * 30 + dependencies * 15 + size * 10 + risk * 20) as u64).max(10),
        );

        let priority = if total_score >= 7.0 {
            Priority::High
        } else if total_score >= 4.0 {
            Priority::Medium
        } else {
            Priority::Low
        };

        Self {
            complexity,
            dependencies,
            size,
            risk,
            urgency,
            total_score,
            effort_seconds,
            priority,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlanTask {
    pub id: TaskId,
    pub objective: String,
    pub steps: Vec<String>,
    pub expected_files: Vec<PathBuf>,
    pub expected_result: String,
    pub dependencies: Vec<TaskId>,
    pub priority: Priority,
    pub status: TaskStatus,
    pub estimate: Estimate,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub id: PlanId,
    pub objective_id: ObjectiveId,
    pub objective_text: String,
    pub tasks: Vec<PlanTask>,
    pub created_at: String,
    pub total_effort: Duration,
}

#[derive(Debug, Clone)]
pub struct ProjectContext {
    pub workspace_path: PathBuf,
    pub file_extensions: Vec<String>,
    pub total_files: usize,
    pub languages: Vec<String>,
}

// ============================================================================
// SimplePlanner
// ============================================================================

pub struct SimplePlanner;

impl Default for SimplePlanner {
    fn default() -> Self {
        Self::new()
    }
}

impl SimplePlanner {
    pub fn new() -> Self {
        Self
    }

    pub fn create_plan(&self, objective_text: &str, ctx: &ProjectContext) -> Plan {
        let objective_id = ObjectiveId::new();
        let plan_id = PlanId::new();

        tracing::info!("========================================");
        tracing::info!("PLANNER: Creating plan");
        tracing::info!("  Plan ID:     {}", plan_id.0);
        tracing::info!("  Objective:   '{}'", objective_text);
        tracing::info!("  Workspace:   {}", ctx.workspace_path.display());
        tracing::info!("  Files:       {}", ctx.total_files);
        tracing::info!("========================================");

        let task_groups = self.decompose(objective_text, ctx);
        let mut tasks: Vec<PlanTask> = Vec::new();

        for (i, group) in task_groups.iter().enumerate() {
            let task_id = TaskId::new();
            let deps: Vec<TaskId> = if i > 0 {
                vec![tasks[i - 1].id.clone()]
            } else {
                vec![]
            };

            let estimate = self.estimate_task(group, &deps, ctx);

            let task = PlanTask {
                id: task_id,
                objective: group.0.clone(),
                steps: group.1.clone(),
                expected_files: group.2.clone(),
                expected_result: group.3.clone(),
                dependencies: deps,
                priority: estimate.priority.clone(),
                status: TaskStatus::Pending,
                estimate,
            };

            tasks.push(task);
        }

        let total_effort: Duration = tasks.iter().map(|t| t.estimate.effort_seconds).sum();

        tracing::info!(
            "[Plan] {} tasks created, total effort ~{}s",
            tasks.len(),
            total_effort.as_secs()
        );
        for (i, task) in tasks.iter().enumerate() {
            tracing::info!(
                "  Task {}: [{}] '{}' — {} steps, ~{}s",
                i + 1,
                task.priority,
                task.objective,
                task.steps.len(),
                task.estimate.effort_seconds.as_secs()
            );
            for (j, step) in task.steps.iter().enumerate() {
                tracing::info!("    Step {}.{}: {}", i + 1, j + 1, step);
            }
            if !task.expected_files.is_empty() {
                tracing::info!("    Expected files: {:?}", task.expected_files);
            }
            tracing::info!("    Expected result: {}", task.expected_result);
        }
        tracing::info!("========================================");

        Plan {
            id: plan_id,
            objective_id,
            objective_text: objective_text.to_string(),
            tasks,
            created_at: chrono::Utc::now().to_rfc3339(),
            total_effort,
        }
    }

    fn decompose(
        &self,
        objective_text: &str,
        ctx: &ProjectContext,
    ) -> Vec<(String, Vec<String>, Vec<PathBuf>, String)> {
        let lower = objective_text.to_lowercase();
        let mut groups: Vec<(String, Vec<String>, Vec<PathBuf>, String)> = Vec::new();

        // Rule 1: Detect "create"/"add"/"new" → creation task
        if lower.contains("create") || lower.contains("add") || lower.contains("new") {
            let objective = self.extract_creation_objective(&lower);
            let files = self.suggest_creation_files(&lower, ctx);
            let steps = self.generate_creation_steps(&objective, &files);
            let result = format!("New {} created successfully", objective);
            groups.push((objective, steps, files, result));
        }

        // Rule 2: Detect "fix"/"bug"/"error"/"issue" → fix task
        if lower.contains("fix")
            || lower.contains("bug")
            || lower.contains("error")
            || lower.contains("issue")
        {
            let objective = self.extract_fix_objective(&lower);
            let files = self.suggest_fix_files(&lower, ctx);
            let steps = self.generate_fix_steps(&objective, &files);
            let result = format!("{} resolved", objective);
            groups.push((objective, steps, files, result));
        }

        // Rule 3: Detect "refactor"/"reorganize"/"restructure" → refactor task
        if lower.contains("refactor")
            || lower.contains("reorganize")
            || lower.contains("restructure")
        {
            let objective = self.extract_refactor_objective(&lower);
            let files = self.suggest_refactor_files(&lower, ctx);
            let steps = self.generate_refactor_steps(&objective, &files);
            let result = format!("{} completed", objective);
            groups.push((objective, steps, files, result));
        }

        // Rule 4: Detect "implement"/"build"/"develop" → implementation task
        if lower.contains("implement") || lower.contains("build") || lower.contains("develop") {
            let objective = self.extract_implementation_objective(&lower);
            let files = self.suggest_implementation_files(&lower, ctx);
            let steps = self.generate_implementation_steps(&objective, &files);
            let result = format!("{} implemented", objective);
            groups.push((objective, steps, files, result));
        }

        // Rule 5: Detect "test"/"testing" → test task
        if lower.contains("test") && !lower.contains("testing") {
            let objective = self.extract_test_objective(&lower);
            let files = self.suggest_test_files(&lower, ctx);
            let steps = self.generate_test_steps(&objective, &files);
            let result = format!("Tests for {} created", objective);
            groups.push((objective, steps, files, result));
        }

        // Rule 6: Detect "update"/"modify"/"change" → modification task
        if lower.contains("update") || lower.contains("modify") || lower.contains("change") {
            let objective = self.extract_modification_objective(&lower);
            let files = self.suggest_modification_files(&lower, ctx);
            let steps = self.generate_modification_steps(&objective, &files);
            let result = format!("{} updated", objective);
            groups.push((objective, steps, files, result));
        }

        // Rule 7: Detect "delete"/"remove" → removal task
        if lower.contains("delete") || lower.contains("remove") {
            let objective = self.extract_removal_objective(&lower);
            let files = self.suggest_removal_files(&lower, ctx);
            let steps = self.generate_removal_steps(&objective, &files);
            let result = format!("{} removed", objective);
            groups.push((objective, steps, files, result));
        }

        // Rule 8: Detect multiple modules separated by "and", ",", "+" → split into tasks
        let modules = self.detect_modules(&lower);
        if modules.len() > 1 && groups.is_empty() {
            for module in &modules {
                let objective = format!("Implement {}", module);
                let files = self.suggest_module_files(module, ctx);
                let steps = vec![
                    format!("Design {} structure", module),
                    format!("Create {} files", module),
                    format!("Implement {} core logic", module),
                    format!("Test {} functionality", module),
                ];
                let result = format!("{} module created", module);
                groups.push((objective, steps, files, result));
            }
        }

        // Fallback: if no rules matched, create a single generic task
        if groups.is_empty() {
            let steps = vec![
                "Analyze objective and understand requirements".to_string(),
                "Identify files to modify or create".to_string(),
                "Implement the requested changes".to_string(),
                "Verify the result".to_string(),
            ];
            let result = format!("Objective '{}' addressed", objective_text);
            groups.push((objective_text.to_string(), steps, vec![], result));
        }

        groups
    }

    // --- Creation rules ---

    fn extract_creation_objective(&self, lower: &str) -> String {
        if lower.contains("module") {
            "New module".to_string()
        } else if lower.contains("function") || lower.contains("func") {
            "New function".to_string()
        } else if lower.contains("class") || lower.contains("struct") {
            "New type".to_string()
        } else if lower.contains("api") || lower.contains("endpoint") {
            "New API endpoint".to_string()
        } else if lower.contains("service") {
            "New service".to_string()
        } else if lower.contains("file") {
            "New file".to_string()
        } else if lower.contains("component") {
            "New component".to_string()
        } else {
            "New feature".to_string()
        }
    }

    fn suggest_creation_files(&self, lower: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if lower.contains("module") || lower.contains("service") {
            files.push(PathBuf::from("src/module.rs"));
        } else if lower.contains("function") || lower.contains("func") {
            files.push(PathBuf::from("src/lib.rs"));
        } else if lower.contains("api") || lower.contains("endpoint") {
            files.push(PathBuf::from("src/api.rs"));
            files.push(PathBuf::from("src/routes.rs"));
        } else if lower.contains("component") {
            files.push(PathBuf::from("src/components/Component.tsx"));
        } else if ctx.file_extensions.contains(&"rs".to_string()) {
            files.push(PathBuf::from("src/main.rs"));
        } else if ctx.file_extensions.contains(&"py".to_string()) {
            files.push(PathBuf::from("src/main.py"));
        } else if ctx.file_extensions.contains(&"ts".to_string())
            || ctx.file_extensions.contains(&"tsx".to_string())
        {
            files.push(PathBuf::from("src/index.ts"));
        }
        files
    }

    fn generate_creation_steps(&self, objective: &str, files: &[PathBuf]) -> Vec<String> {
        let mut steps = vec![
            format!("Analyze requirements for {}", objective),
            format!("Design {} structure", objective),
        ];
        if !files.is_empty() {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            steps.push(format!("Create files: {}", names.join(", ")));
        } else {
            steps.push("Determine files to create".to_string());
        }
        steps.push(format!("Implement {} logic", objective));
        steps.push("Verify creation".to_string());
        steps
    }

    // --- Fix rules ---

    fn extract_fix_objective(&self, lower: &str) -> String {
        if lower.contains("compile") || lower.contains("compilation") {
            "Compilation error fix".to_string()
        } else if lower.contains("runtime") {
            "Runtime error fix".to_string()
        } else if lower.contains("test") {
            "Test failure fix".to_string()
        } else if lower.contains("logic") {
            "Logic error fix".to_string()
        } else if lower.contains("type") || lower.contains("typing") {
            "Type error fix".to_string()
        } else {
            "Bug fix".to_string()
        }
    }

    fn suggest_fix_files(&self, lower: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if lower.contains("test") {
            if ctx.file_extensions.contains(&"rs".to_string()) {
                files.push(PathBuf::from("tests/test.rs"));
            } else if ctx.file_extensions.contains(&"py".to_string()) {
                files.push(PathBuf::from("tests/test.py"));
            }
        } else if lower.contains("compile") || lower.contains("type") {
            if ctx.file_extensions.contains(&"rs".to_string()) {
                files.push(PathBuf::from("src/main.rs"));
            } else if ctx.file_extensions.contains(&"ts".to_string()) {
                files.push(PathBuf::from("src/index.ts"));
            }
        }
        files
    }

    fn generate_fix_steps(&self, objective: &str, files: &[PathBuf]) -> Vec<String> {
        let mut steps = vec![
            format!("Identify {}", objective),
            "Analyze error message and stack trace".to_string(),
        ];
        if !files.is_empty() {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            steps.push(format!("Locate issue in: {}", names.join(", ")));
        } else {
            steps.push("Locate affected files".to_string());
        }
        steps.push("Apply fix".to_string());
        steps.push("Verify fix resolves the issue".to_string());
        steps
    }

    // --- Refactor rules ---

    fn extract_refactor_objective(&self, lower: &str) -> String {
        if lower.contains("rename") {
            "Rename refactoring".to_string()
        } else if lower.contains("extract") {
            "Extract refactoring".to_string()
        } else if lower.contains("move") {
            "Move refactoring".to_string()
        } else if lower.contains("simplify") {
            "Simplify refactoring".to_string()
        } else {
            "Code refactoring".to_string()
        }
    }

    fn suggest_refactor_files(&self, _lower: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        if ctx.file_extensions.contains(&"rs".to_string()) {
            vec![PathBuf::from("src/lib.rs")]
        } else if ctx.file_extensions.contains(&"py".to_string()) {
            vec![PathBuf::from("src/module.py")]
        } else {
            vec![]
        }
    }

    fn generate_refactor_steps(&self, objective: &str, files: &[PathBuf]) -> Vec<String> {
        let mut steps = vec![
            format!("Analyze current state for {}", objective),
            "Identify code to refactor".to_string(),
        ];
        if !files.is_empty() {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            steps.push(format!("Modify: {}", names.join(", ")));
        }
        steps.push("Verify behavior unchanged".to_string());
        steps.push("Run tests".to_string());
        steps
    }

    // --- Implementation rules ---

    fn extract_implementation_objective(&self, lower: &str) -> String {
        if lower.contains("feature") {
            "Feature implementation".to_string()
        } else if lower.contains("algorithm") {
            "Algorithm implementation".to_string()
        } else if lower.contains("interface") {
            "Interface implementation".to_string()
        } else if lower.contains("handler") {
            "Handler implementation".to_string()
        } else {
            "Implementation".to_string()
        }
    }

    fn suggest_implementation_files(&self, lower: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if lower.contains("handler") || lower.contains("api") {
            files.push(PathBuf::from("src/handler.rs"));
        } else if lower.contains("interface") {
            files.push(PathBuf::from("src/traits.rs"));
        } else if ctx.file_extensions.contains(&"rs".to_string()) {
            files.push(PathBuf::from("src/lib.rs"));
        } else if ctx.file_extensions.contains(&"py".to_string()) {
            files.push(PathBuf::from("src/module.py"));
        }
        files
    }

    fn generate_implementation_steps(&self, objective: &str, files: &[PathBuf]) -> Vec<String> {
        let mut steps = vec![
            format!("Design {}", objective),
            "Define public API".to_string(),
        ];
        if !files.is_empty() {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            steps.push(format!("Create/modify: {}", names.join(", ")));
        }
        steps.push("Write implementation".to_string());
        steps.push("Add tests".to_string());
        steps
    }

    // --- Test rules ---

    fn extract_test_objective(&self, lower: &str) -> String {
        if lower.contains("unit") {
            "Unit tests".to_string()
        } else if lower.contains("integration") {
            "Integration tests".to_string()
        } else if lower.contains("e2e") || lower.contains("end-to-end") {
            "E2E tests".to_string()
        } else {
            "Tests".to_string()
        }
    }

    fn suggest_test_files(&self, _lower: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        if ctx.file_extensions.contains(&"rs".to_string()) {
            vec![PathBuf::from("tests/integration_test.rs")]
        } else if ctx.file_extensions.contains(&"py".to_string()) {
            vec![PathBuf::from("tests/test_module.py")]
        } else {
            vec![]
        }
    }

    fn generate_test_steps(&self, objective: &str, files: &[PathBuf]) -> Vec<String> {
        let mut steps = vec![
            format!("Identify what to test for {}", objective),
            "Define test cases".to_string(),
        ];
        if !files.is_empty() {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            steps.push(format!("Create test files: {}", names.join(", ")));
        }
        steps.push("Write test code".to_string());
        steps.push("Run tests and verify".to_string());
        steps
    }

    // --- Modification rules ---

    fn extract_modification_objective(&self, lower: &str) -> String {
        if lower.contains("config") || lower.contains("configuration") {
            "Configuration update".to_string()
        } else if lower.contains("dependency") {
            "Dependency update".to_string()
        } else if lower.contains("behavior") {
            "Behavior modification".to_string()
        } else {
            "Code modification".to_string()
        }
    }

    fn suggest_modification_files(&self, lower: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if lower.contains("config") || lower.contains("configuration") {
            if ctx.file_extensions.contains(&"rs".to_string()) {
                files.push(PathBuf::from("Cargo.toml"));
            }
            files.push(PathBuf::from("config.toml"));
        } else if lower.contains("readme") {
            files.push(PathBuf::from("README.md"));
        }
        files
    }

    fn generate_modification_steps(&self, objective: &str, files: &[PathBuf]) -> Vec<String> {
        let mut steps = vec![
            format!("Identify {} scope", objective),
            "Locate code to modify".to_string(),
        ];
        if !files.is_empty() {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            steps.push(format!("Modify: {}", names.join(", ")));
        }
        steps.push("Verify changes".to_string());
        steps
    }

    // --- Removal rules ---

    fn extract_removal_objective(&self, lower: &str) -> String {
        if lower.contains("unused") {
            "Unused code removal".to_string()
        } else if lower.contains("deprecated") {
            "Deprecated code removal".to_string()
        } else {
            "Removal".to_string()
        }
    }

    fn suggest_removal_files(&self, _lower: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        if ctx.file_extensions.contains(&"rs".to_string()) {
            vec![PathBuf::from("src/old_module.rs")]
        } else {
            vec![]
        }
    }

    fn generate_removal_steps(&self, objective: &str, files: &[PathBuf]) -> Vec<String> {
        let mut steps = vec![
            format!("Identify {}", objective),
            "Check for references/usages".to_string(),
        ];
        if !files.is_empty() {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            steps.push(format!("Remove: {}", names.join(", ")));
        }
        steps.push("Update references".to_string());
        steps.push("Verify build".to_string());
        steps
    }

    // --- Module detection ---

    fn detect_modules(&self, lower: &str) -> Vec<String> {
        let mut modules = Vec::new();
        let module_keywords = [
            "auth",
            "authentication",
            "login",
            "database",
            "db",
            "storage",
            "api",
            "rest",
            "graphql",
            "cache",
            "caching",
            "logging",
            "logger",
            "config",
            "configuration",
            "test",
            "testing",
            "ui",
            "frontend",
            "worker",
            "queue",
            "email",
            "mail",
            "payment",
            "billing",
            "user",
            "users",
            "product",
            "products",
            "order",
            "orders",
            "inventory",
            "stock",
            "report",
            "reports",
        ];
        for keyword in &module_keywords {
            if lower.contains(keyword) {
                modules.push(keyword.to_string());
            }
        }
        modules
    }

    fn suggest_module_files(&self, module: &str, ctx: &ProjectContext) -> Vec<PathBuf> {
        if ctx.file_extensions.contains(&"rs".to_string()) {
            vec![
                PathBuf::from(format!("src/{}.rs", module)),
                PathBuf::from(format!("src/{}/mod.rs", module)),
            ]
        } else if ctx.file_extensions.contains(&"py".to_string()) {
            vec![
                PathBuf::from(format!("src/{}.py", module)),
                PathBuf::from(format!("src/{}/__init__.py", module)),
            ]
        } else if ctx.file_extensions.contains(&"ts".to_string())
            || ctx.file_extensions.contains(&"tsx".to_string())
        {
            vec![
                PathBuf::from(format!("src/{}.ts", module)),
                PathBuf::from(format!("src/{}.tsx", module)),
            ]
        } else {
            vec![PathBuf::from(format!("src/{}", module))]
        }
    }

    // --- Estimate ---

    fn estimate_task(
        &self,
        group: &(String, Vec<String>, Vec<PathBuf>, String),
        deps: &[TaskId],
        ctx: &ProjectContext,
    ) -> Estimate {
        let objective_lower = group.0.to_lowercase();

        // Complexity (1-10)
        let complexity =
            if objective_lower.contains("complex") || objective_lower.contains("architecture") {
                9
            } else if objective_lower.contains("module") || objective_lower.contains("service") {
                7
            } else if objective_lower.contains("function") || objective_lower.contains("api") {
                5
            } else if objective_lower.contains("fix") || objective_lower.contains("update") {
                4
            } else {
                5
            };

        // Dependencies (1-10)
        let dependency_count = deps.len();
        let dep_score = (dependency_count as u32 * 3).min(10);

        // Size (1-10) based on expected files count
        let file_count = group.2.len() as u32;
        let size = if file_count >= 5 {
            8
        } else if file_count >= 3 {
            6
        } else if file_count >= 1 {
            4
        } else {
            3
        };

        // Risk (1-10)
        let risk = if objective_lower.contains("delete") || objective_lower.contains("remove") {
            7
        } else if objective_lower.contains("refactor") {
            6
        } else if objective_lower.contains("fix") || objective_lower.contains("bug") {
            5
        } else if objective_lower.contains("create") || objective_lower.contains("add") {
            3
        } else {
            4
        };

        // Urgency (1-10) based on project context
        let urgency = if ctx.total_files == 0 {
            8 // new project, everything is urgent
        } else if ctx.total_files < 10 {
            6
        } else {
            5
        };

        Estimate::new(complexity, dep_score, size, risk, urgency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_ctx() -> ProjectContext {
        ProjectContext {
            workspace_path: PathBuf::from("/test/project"),
            file_extensions: vec!["rs".to_string(), "toml".to_string()],
            total_files: 15,
            languages: vec!["Rust".to_string()],
        }
    }

    fn test_ctx_empty() -> ProjectContext {
        ProjectContext {
            workspace_path: PathBuf::from("/test/new_project"),
            file_extensions: vec!["rs".to_string()],
            total_files: 0,
            languages: vec!["Rust".to_string()],
        }
    }

    #[test]
    fn test_plan_id_unique() {
        let a = PlanId::new();
        let b = PlanId::new();
        assert_ne!(a.0, b.0);
    }

    #[test]
    fn test_task_id_unique() {
        let a = TaskId::new();
        let b = TaskId::new();
        assert_ne!(a.0, b.0);
    }

    #[test]
    fn test_objective_id_unique() {
        let a = ObjectiveId::new();
        let b = ObjectiveId::new();
        assert_ne!(a.0, b.0);
    }

    #[test]
    fn test_task_status_display() {
        assert_eq!(TaskStatus::Pending.to_string(), "Pending");
        assert_eq!(TaskStatus::Completed.to_string(), "Completed");
        assert_eq!(TaskStatus::Failed.to_string(), "Failed");
    }

    #[test]
    fn test_priority_ordering() {
        assert!(Priority::Critical > Priority::High);
        assert!(Priority::High > Priority::Medium);
        assert!(Priority::Medium > Priority::Low);
    }

    #[test]
    fn test_priority_display() {
        assert_eq!(Priority::Low.to_string(), "Low");
        assert_eq!(Priority::High.to_string(), "High");
    }

    #[test]
    fn test_estimate_high_score() {
        let e = Estimate::new(9, 8, 7, 6, 8);
        assert!(
            e.total_score >= 7.0,
            "Expected >= 7.0, got {}",
            e.total_score
        );
        assert_eq!(e.priority, Priority::High);
    }

    #[test]
    fn test_estimate_medium_score() {
        let e = Estimate::new(5, 4, 4, 3, 5);
        assert!(
            e.total_score >= 4.0,
            "Expected >= 4.0, got {}",
            e.total_score
        );
        assert!(e.total_score < 7.0, "Expected < 7.0, got {}", e.total_score);
        assert_eq!(e.priority, Priority::Medium);
    }

    #[test]
    fn test_estimate_low_score() {
        let e = Estimate::new(1, 0, 1, 1, 1);
        assert!(e.total_score < 4.0, "Expected < 4.0, got {}", e.total_score);
        assert_eq!(e.priority, Priority::Low);
    }

    #[test]
    fn test_create_plan_create_task() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Create a new module for authentication", &ctx);

        assert!(!plan.id.0.is_empty());
        assert!(!plan.objective_id.0.is_empty());
        assert_eq!(
            plan.objective_text,
            "Create a new module for authentication"
        );
        assert!(!plan.tasks.is_empty());
        assert!(plan.total_effort > Duration::ZERO);

        let task = &plan.tasks[0];
        assert!(
            task.objective.to_lowercase().contains("module")
                || task.objective.to_lowercase().contains("creation")
        );
        assert!(!task.steps.is_empty());
        assert!(!task.expected_result.is_empty());
    }

    #[test]
    fn test_create_plan_fix_task() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Fix the compilation error in main.rs", &ctx);

        assert!(!plan.tasks.is_empty());
        let task = &plan.tasks[0];
        assert!(
            task.objective.to_lowercase().contains("fix")
                || task.objective.to_lowercase().contains("compilation")
        );
        assert!(!task.steps.is_empty());
    }

    #[test]
    fn test_create_plan_refactor_task() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Refactor the database module for better performance", &ctx);

        assert!(!plan.tasks.is_empty());
        let task = &plan.tasks[0];
        assert!(task.objective.to_lowercase().contains("refactor"));
        assert!(!task.steps.is_empty());
    }

    #[test]
    fn test_create_plan_implement_task() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Implement a caching layer for the API", &ctx);

        assert!(!plan.tasks.is_empty());
        let task = &plan.tasks[0];
        assert!(
            task.objective.to_lowercase().contains("implementation")
                || task.objective.to_lowercase().contains("cache")
        );
    }

    #[test]
    fn test_create_plan_test_task() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Write unit tests for the parser", &ctx);

        assert!(!plan.tasks.is_empty());
        let task = &plan.tasks[0];
        assert!(task.objective.to_lowercase().contains("test"));
    }

    #[test]
    fn test_create_plan_multiple_modules() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Need auth and database support", &ctx);

        assert!(
            plan.tasks.len() >= 2,
            "Expected at least 2 tasks, got {}",
            plan.tasks.len()
        );
        let objectives: Vec<String> = plan
            .tasks
            .iter()
            .map(|t| t.objective.to_lowercase())
            .collect();
        assert!(
            objectives.iter().any(|o| o.contains("auth")),
            "Expected auth task"
        );
        assert!(
            objectives.iter().any(|o| o.contains("database")),
            "Expected database task"
        );
    }

    #[test]
    fn test_create_plan_generic_fallback() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Make everything better", &ctx);

        assert_eq!(plan.tasks.len(), 1);
        let task = &plan.tasks[0];
        assert!(task.steps.len() >= 3);
    }

    #[test]
    fn test_create_plan_dependencies_chain() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Create a new module for user management", &ctx);

        if plan.tasks.len() > 1 {
            for (i, task) in plan.tasks.iter().enumerate() {
                if i == 0 {
                    assert!(
                        task.dependencies.is_empty(),
                        "First task should have no dependencies"
                    );
                } else {
                    assert_eq!(
                        task.dependencies.len(),
                        1,
                        "Each task should depend on previous"
                    );
                }
            }
        }
    }

    #[test]
    fn test_create_plan_with_empty_project() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx_empty();
        let plan = planner.create_plan("Create the initial project structure", &ctx);

        assert!(!plan.tasks.is_empty());
        assert!(plan.total_effort > Duration::ZERO);
    }

    #[test]
    fn test_create_plan_with_modification() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Modify the config file to use a different port", &ctx);

        assert!(!plan.tasks.is_empty());
        let task = &plan.tasks[0];
        let obj = task.objective.to_lowercase();
        assert!(
            obj.contains("config") || obj.contains("modification") || obj.contains("code"),
            "Expected modification-related objective, got: {}",
            task.objective
        );
    }

    #[test]
    fn test_create_plan_with_removal() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Remove unused functions from the codebase", &ctx);

        assert!(!plan.tasks.is_empty());
        let task = &plan.tasks[0];
        assert!(
            task.objective.to_lowercase().contains("removal")
                || task.objective.to_lowercase().contains("unused")
        );
    }

    #[test]
    fn test_plan_serialization() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Create a new module", &ctx);

        let json = serde_json::to_string(&plan).unwrap();
        let deserialized: Plan = serde_json::from_str(&json).unwrap();
        assert_eq!(plan.id.0, deserialized.id.0);
        assert_eq!(plan.tasks.len(), deserialized.tasks.len());
        assert_eq!(plan.objective_text, deserialized.objective_text);
    }

    #[test]
    fn test_estimate_effort_seconds_nonzero() {
        let e = Estimate::new(5, 3, 4, 3, 5);
        assert!(e.effort_seconds > Duration::ZERO);
    }

    #[test]
    fn test_plan_total_effort_sum() {
        let planner = SimplePlanner::new();
        let ctx = test_ctx();
        let plan = planner.create_plan("Create auth module and fix tests", &ctx);

        let sum: Duration = plan.tasks.iter().map(|t| t.estimate.effort_seconds).sum();
        assert_eq!(plan.total_effort, sum);
    }
}
