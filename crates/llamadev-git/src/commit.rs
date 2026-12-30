pub struct GitCommit;

impl GitCommit {
    pub async fn commit(&self, message: &str) -> anyhow::Result<String> {
        let _ = message;
        Ok(String::new())
    }
}
