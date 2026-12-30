use super::error_parser::BuildError;

pub struct BuildFixer;

impl BuildFixer {
    pub async fn fix_errors(&self, errors: &[BuildError]) -> anyhow::Result<()> {
        let _ = errors;
        Ok(())
    }
}
