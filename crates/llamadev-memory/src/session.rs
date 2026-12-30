pub struct SessionMemory;

impl Default for SessionMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionMemory {
    pub fn new() -> Self {
        Self
    }

    pub fn save(&self) -> anyhow::Result<()> {
        Ok(())
    }

    pub fn load(&self) -> anyhow::Result<()> {
        Ok(())
    }
}
