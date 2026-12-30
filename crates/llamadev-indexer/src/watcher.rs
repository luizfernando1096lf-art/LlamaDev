pub struct FileWatcher;

impl Default for FileWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl FileWatcher {
    pub fn new() -> Self {
        Self
    }

    pub async fn watch(&self, path: &str) -> anyhow::Result<()> {
        let _ = path;
        Ok(())
    }

    pub async fn stop(&self) -> anyhow::Result<()> {
        Ok(())
    }
}
