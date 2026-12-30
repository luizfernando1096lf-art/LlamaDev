pub struct VectorIndex;

impl Default for VectorIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl VectorIndex {
    pub fn new() -> Self {
        Self
    }

    pub fn add(&mut self, id: &str, vector: Vec<f32>) -> anyhow::Result<()> {
        let _ = (id, vector);
        Ok(())
    }

    pub fn search(&self, query: &[f32], top_k: usize) -> anyhow::Result<Vec<(String, f32)>> {
        let _ = (query, top_k);
        Ok(Vec::new())
    }
}
