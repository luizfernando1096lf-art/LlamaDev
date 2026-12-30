pub struct ProjectMemory;

impl Default for ProjectMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectMemory {
    pub fn new() -> Self {
        Self
    }

    pub fn store_fact(&self, key: &str, value: &str) -> anyhow::Result<()> {
        let _ = (key, value);
        Ok(())
    }

    pub fn get_fact(&self, key: &str) -> anyhow::Result<Option<String>> {
        let _ = key;
        Ok(None)
    }
}
