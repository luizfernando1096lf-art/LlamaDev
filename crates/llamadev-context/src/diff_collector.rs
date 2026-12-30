pub struct DiffCollector;

impl DiffCollector {
    pub fn collect_changes(&self, base_ref: &str) -> anyhow::Result<Vec<String>> {
        let _ = base_ref;
        Ok(Vec::new())
    }
}
