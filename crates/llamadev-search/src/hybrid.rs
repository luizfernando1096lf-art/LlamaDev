pub struct HybridSearch;

impl Default for HybridSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl HybridSearch {
    pub fn new() -> Self {
        Self
    }

    pub async fn search(&self, query: &str, top_k: usize) -> anyhow::Result<Vec<String>> {
        let _ = (query, top_k);
        Ok(Vec::new())
    }
}
