pub struct LearningMemory;

impl Default for LearningMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl LearningMemory {
    pub fn new() -> Self {
        Self
    }

    pub fn record_outcome(&self, task: &str, success: bool) -> anyhow::Result<()> {
        let _ = (task, success);
        Ok(())
    }

    pub fn get_suggestions(&self, task: &str) -> anyhow::Result<Vec<String>> {
        let _ = task;
        Ok(Vec::new())
    }
}
