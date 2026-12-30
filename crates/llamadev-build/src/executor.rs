pub struct BuildExecutor;

impl BuildExecutor {
    pub async fn execute(&self, command: &str) -> anyhow::Result<BuildExecutorResult> {
        let _ = command;
        Ok(BuildExecutorResult {
            success: true,
            output: String::new(),
            errors: Vec::new(),
        })
    }
}

pub struct BuildExecutorResult {
    pub success: bool,
    pub output: String,
    pub errors: Vec<String>,
}
