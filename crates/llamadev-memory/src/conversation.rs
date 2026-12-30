pub struct ConversationMemory;

impl Default for ConversationMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversationMemory {
    pub fn new() -> Self {
        Self
    }

    pub fn add_message(&self, role: &str, content: &str) -> anyhow::Result<()> {
        let _ = (role, content);
        Ok(())
    }

    pub fn get_history(&self, limit: usize) -> anyhow::Result<Vec<(String, String)>> {
        let _ = limit;
        Ok(Vec::new())
    }
}
