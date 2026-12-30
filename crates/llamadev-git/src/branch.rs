pub struct GitBranch;

impl GitBranch {
    pub fn current_branch(&self) -> anyhow::Result<String> {
        Ok(String::new())
    }

    pub fn create_branch(&self, name: &str) -> anyhow::Result<()> {
        let _ = name;
        Ok(())
    }
}
