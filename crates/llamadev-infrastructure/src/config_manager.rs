use llamadev_common::config::AppConfig;
use llamadev_common::user_config::UserConfig;
use std::path::{Path, PathBuf};

pub struct ConfigManager {
    project_path: PathBuf,
    config_path: PathBuf,
    user_config_path: PathBuf,
}

impl ConfigManager {
    pub fn new(project_path: &Path) -> Self {
        let llamadev_dir = project_path.join(".llamadev");
        Self {
            project_path: project_path.to_path_buf(),
            config_path: llamadev_dir.join("config.json"),
            user_config_path: llamadev_dir.join("user.toml"),
        }
    }

    pub fn load(&self) -> anyhow::Result<AppConfig> {
        if self.config_path.exists() {
            let meta = std::fs::metadata(&self.config_path)?;
            if meta.len() > 1024 * 1024 {
                anyhow::bail!("Config file too large");
            }
            let content = std::fs::read_to_string(&self.config_path)?;
            let config: AppConfig = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            Ok(AppConfig::default_with_project(&self.project_path))
        }
    }

    pub fn save(&self, config: &AppConfig) -> anyhow::Result<()> {
        // Validate project_path is canonical and config_path is within it
        let canonical_project = self
            .project_path
            .canonicalize()
            .unwrap_or_else(|_| self.project_path.clone());
        let canonical_config = self
            .config_path
            .canonicalize()
            .unwrap_or_else(|_| self.config_path.clone());
        // If config exists, ensure it is within project
        if self.config_path.exists() && !canonical_config.starts_with(&canonical_project) {
            anyhow::bail!("Config path escapes project directory");
        }
        if let Some(parent) = self.config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(config)?;
        if content.len() > 1024 * 1024 {
            anyhow::bail!("Config content too large");
        }
        let tmp = self.config_path.with_extension("tmp");
        std::fs::write(&tmp, &content)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&tmp, &self.config_path)?;
        let _ = std::fs::remove_file(&tmp);
        Ok(())
    }

    pub fn exists(&self) -> bool {
        self.config_path.exists()
    }

    pub fn project_path(&self) -> &Path {
        &self.project_path
    }

    pub fn load_user_config(&self) -> anyhow::Result<UserConfig> {
        UserConfig::load_from(&self.user_config_path).map_err(|e| anyhow::anyhow!("{}", e))
    }

    pub fn save_user_config(&self, config: &UserConfig) -> anyhow::Result<()> {
        config
            .save_to(&self.user_config_path)
            .map_err(|e| anyhow::anyhow!("{}", e))
    }

    pub fn user_config_exists(&self) -> bool {
        self.user_config_path.exists()
    }

    pub fn user_config_path(&self) -> &Path {
        &self.user_config_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn setup() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "llamadev_config_manager_test_{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn teardown(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_load_default_when_no_file() {
        let dir = setup();
        let manager = ConfigManager::new(&dir);
        let config = manager.load().unwrap();
        assert_eq!(config.model.endpoint, "http://localhost:8080");
        teardown(&dir);
    }

    #[test]
    fn test_save_and_load_project_config() {
        let dir = setup();
        let manager = ConfigManager::new(&dir);
        let mut config = AppConfig::default_with_project(&dir);
        config.model.name = "test-model".to_string();
        manager.save(&config).unwrap();

        let loaded = manager.load().unwrap();
        assert_eq!(loaded.model.name, "test-model");
        teardown(&dir);
    }

    #[test]
    fn test_load_user_config_default() {
        let dir = setup();
        let manager = ConfigManager::new(&dir);
        let config = manager.load_user_config().unwrap();
        assert_eq!(config.server.port, 8080);
        teardown(&dir);
    }

    #[test]
    fn test_save_and_load_user_config() {
        let dir = setup();
        let manager = ConfigManager::new(&dir);
        let mut config = UserConfig::default();
        config.server.port = 5000;
        config.inference.n_gpu_layers = 35;
        manager.save_user_config(&config).unwrap();

        let loaded = manager.load_user_config().unwrap();
        assert_eq!(loaded.server.port, 5000);
        assert_eq!(loaded.inference.n_gpu_layers, 35);
        teardown(&dir);
    }

    #[test]
    fn test_user_config_exists() {
        let dir = setup();
        let manager = ConfigManager::new(&dir);
        assert!(!manager.user_config_exists());

        let config = UserConfig::default();
        manager.save_user_config(&config).unwrap();
        assert!(manager.user_config_exists());
        teardown(&dir);
    }

    #[test]
    fn test_user_config_file_is_toml() {
        let dir = setup();
        let manager = ConfigManager::new(&dir);
        let config = UserConfig::default();
        manager.save_user_config(&config).unwrap();

        let content = fs::read_to_string(manager.user_config_path()).unwrap();
        assert!(content.contains("[server]"));
        assert!(content.contains("[inference]"));
        teardown(&dir);
    }
}
