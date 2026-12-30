use std::path::Path;

pub struct GitRepository;

impl GitRepository {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let _ = path;
        Ok(Self)
    }

    pub fn is_git_repository(path: &Path) -> bool {
        path.join(".git").exists()
    }
}
