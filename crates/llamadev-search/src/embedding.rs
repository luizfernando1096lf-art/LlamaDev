pub struct EmbeddingModel;

impl Default for EmbeddingModel {
    fn default() -> Self {
        Self::new()
    }
}

impl EmbeddingModel {
    pub fn new() -> Self {
        Self
    }

    pub async fn embed(&self, text: &str) -> anyhow::Result<Vec<f32>> {
        let _ = text;
        Ok(Vec::new())
    }
}
