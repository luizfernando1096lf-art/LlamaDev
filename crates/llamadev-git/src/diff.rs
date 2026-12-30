pub struct GitDiff;

impl GitDiff {
    pub fn get_diff(&self, reference: Option<&str>) -> anyhow::Result<String> {
        let _ = reference;
        Ok(String::new())
    }
}
