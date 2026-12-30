pub struct ProcessHandle;

impl ProcessHandle {
    pub fn id(&self) -> u32 {
        0
    }

    pub async fn kill(&self) -> anyhow::Result<()> {
        Ok(())
    }

    pub async fn wait(&self) -> anyhow::Result<i32> {
        Ok(0)
    }
}
