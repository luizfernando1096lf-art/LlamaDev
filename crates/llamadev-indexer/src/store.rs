pub struct IndexStore;

impl Default for IndexStore {
    fn default() -> Self {
        Self::new()
    }
}

impl IndexStore {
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
