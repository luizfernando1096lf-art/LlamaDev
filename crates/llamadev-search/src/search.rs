pub struct SemanticSearch;

impl Default for SemanticSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl SemanticSearch {
    pub fn new() -> Self {
        Self
    }

    pub async fn search(&self, query: &str, top_k: usize) -> anyhow::Result<Vec<String>> {
        let _ = (query, top_k);
        Ok(Vec::new())
    }
}
