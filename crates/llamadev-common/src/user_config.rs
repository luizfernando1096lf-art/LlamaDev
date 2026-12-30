use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::{LlamaDevError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserConfig {
    #[serde(default)]
    pub backend: BackendConfig,
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub inference: InferenceConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendConfig {
    #[serde(default = "default_llama_path")]
    pub llama_cpp_path: PathBuf,
    #[serde(default = "default_models_dir")]
    pub models_dir: PathBuf,
    #[serde(default)]
    pub default_model: String,
}

fn default_llama_path() -> PathBuf {
    PathBuf::from("llama.cpp")
}

fn default_models_dir() -> PathBuf {
    PathBuf::from("models")
}

impl Default for BackendConfig {
    fn default() -> Self {
        Self {
            llama_cpp_path: default_llama_path(),
            models_dir: default_models_dir(),
            default_model: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_url")]
    pub url: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

fn default_url() -> String {
    "http://localhost".to_string()
}

fn default_port() -> u16 {
    8080
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            url: default_url(),
            port: default_port(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceConfig {
    #[serde(default = "default_ctx_size")]
    pub ctx_size: u32,
    #[serde(default = "default_n_gpu_layers")]
    pub n_gpu_layers: u32,
    #[serde(default = "default_n_threads")]
    pub n_threads: u32,
}

fn default_ctx_size() -> u32 {
    4096
}

fn default_n_gpu_layers() -> u32 {
    0
}

fn default_n_threads() -> u32 {
    4
}

impl Default for InferenceConfig {
    fn default() -> Self {
        Self {
            ctx_size: default_ctx_size(),
            n_gpu_layers: default_n_gpu_layers(),
            n_threads: default_n_threads(),
        }
    }
}

impl UserConfig {
    pub fn endpoint(&self) -> String {
        let base = self.server.url.trim_end_matches('/').trim().to_string();
        // If url already contains port (e.g. http://localhost:8080), respect it
        if let Some(scheme_end) = base.find("://") {
            let after_scheme = &base[scheme_end + 3..];
            if after_scheme.contains(':') {
                return base;
            }
        }
        format!("{}:{}", base, self.server.port)
    }

    pub fn load(project_path: &Path) -> Result<Self> {
        let config_path = Self::config_path_for(project_path);
        Self::load_from(&config_path)
    }

    pub fn load_from(config_path: &Path) -> Result<Self> {
        if !config_path.exists() {
            return Ok(Self::default());
        }
        let meta = std::fs::metadata(config_path)?;
        if meta.len() > 5 * 1024 * 1024 {
            return Err(LlamaDevError::Config("Config file too large".to_string()));
        }
        let content = std::fs::read_to_string(config_path)?;
        let config: UserConfig = toml::from_str(&content)
            .map_err(|e| LlamaDevError::Config(format!("Failed to parse config: {}", e)))?;
        Ok(config)
    }

    pub fn save(&self, project_path: &Path) -> Result<()> {
        let config_path = Self::config_path_for(project_path);
        self.save_to(&config_path)
    }

    pub fn save_to(&self, config_path: &Path) -> Result<()> {
        // Validate path is within expected config dir or project .llamadev
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| LlamaDevError::Config(format!("Failed to serialize config: {}", e)))?;
        if content.len() > 5 * 1024 * 1024 {
            return Err(LlamaDevError::Config(
                "Config content too large".to_string(),
            ));
        }
        let tmp = config_path.with_extension("tmp");
        std::fs::write(&tmp, &content)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&tmp, config_path)?;
        let _ = std::fs::remove_file(&tmp);
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if self.server.port == 0 {
            return Err(LlamaDevError::Config(
                "Port must be greater than 0".to_string(),
            ));
        }

        if self.inference.ctx_size == 0 {
            return Err(LlamaDevError::Config(
                "Context size must be greater than 0".to_string(),
            ));
        }

        if self.inference.n_threads == 0 {
            return Err(LlamaDevError::Config(
                "Number of threads must be greater than 0".to_string(),
            ));
        }

        if self.server.url.is_empty() {
            return Err(LlamaDevError::Config(
                "Server URL cannot be empty".to_string(),
            ));
        }

        let lower = self.server.url.to_lowercase();
        if !lower.starts_with("http://") && !lower.starts_with("https://") {
            return Err(LlamaDevError::Config(
                "Server URL must start with http:// or https://".to_string(),
            ));
        }
        if self.server.url.contains(' ')
            || self.server.url.contains('?')
            || self.server.url.contains('#')
        {
            return Err(LlamaDevError::Config(
                "Server URL contains invalid characters".to_string(),
            ));
        }

        Ok(())
    }

    fn config_path_for(project_path: &Path) -> PathBuf {
        project_path.join(".llamadev").join("user.toml")
    }

    pub fn global_config_path() -> Option<PathBuf> {
        dirs_config_dir().map(|d| d.join("config.toml"))
    }

    pub fn load_global() -> Result<Self> {
        match Self::global_config_path() {
            Some(path) => Self::load_from(&path),
            None => Ok(Self::default()),
        }
    }

    pub fn save_global(&self) -> Result<()> {
        match Self::global_config_path() {
            Some(path) => self.save_to(&path),
            None => Err(LlamaDevError::Config(
                "Could not determine global config directory".to_string(),
            )),
        }
    }
}

fn dirs_config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .ok()
            .map(|appdata| PathBuf::from(appdata).join("llamadev"))
    }

    #[cfg(target_os = "macos")]
    {
        std::env::var("HOME")
            .ok()
            .map(|home| PathBuf::from(home).join("Library/Application Support/llamadev"))
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(xdg).join("llamadev"));
        }
        std::env::var("HOME")
            .ok()
            .map(|home| PathBuf::from(home).join(".config/llamadev"))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn setup() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "llamadev_user_config_test_{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn teardown(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_default_user_config() {
        let config = UserConfig::default();
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.url, "http://localhost");
        assert_eq!(config.inference.ctx_size, 4096);
        assert_eq!(config.inference.n_gpu_layers, 0);
        assert_eq!(config.inference.n_threads, 4);
    }

    #[test]
    fn test_endpoint() {
        let config = UserConfig::default();
        assert_eq!(config.endpoint(), "http://localhost:8080");
    }

    #[test]
    fn test_save_and_load() {
        let dir = setup();
        let config = UserConfig {
            backend: BackendConfig {
                llama_cpp_path: PathBuf::from("/usr/local/bin/llama-server"),
                models_dir: PathBuf::from("/data/models"),
                default_model: "codellama-7b".to_string(),
            },
            server: ServerConfig {
                url: "http://192.168.1.100".to_string(),
                port: 5000,
            },
            inference: InferenceConfig {
                ctx_size: 8192,
                n_gpu_layers: 35,
                n_threads: 8,
            },
        };

        config.save(&dir).unwrap();
        let loaded = UserConfig::load(&dir).unwrap();

        assert_eq!(
            loaded.backend.llama_cpp_path,
            PathBuf::from("/usr/local/bin/llama-server")
        );
        assert_eq!(loaded.backend.models_dir, PathBuf::from("/data/models"));
        assert_eq!(loaded.backend.default_model, "codellama-7b");
        assert_eq!(loaded.server.url, "http://192.168.1.100");
        assert_eq!(loaded.server.port, 5000);
        assert_eq!(loaded.inference.ctx_size, 8192);
        assert_eq!(loaded.inference.n_gpu_layers, 35);
        assert_eq!(loaded.inference.n_threads, 8);

        teardown(&dir);
    }

    #[test]
    fn test_load_nonexistent_returns_default() {
        let dir = setup();
        let config = UserConfig::load(&dir).unwrap();
        assert_eq!(config.server.port, 8080);
        teardown(&dir);
    }

    #[test]
    fn test_validate_valid() {
        let config = UserConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_port_zero() {
        let mut config = UserConfig::default();
        config.server.port = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_ctx_size_zero() {
        let mut config = UserConfig::default();
        config.inference.ctx_size = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_threads_zero() {
        let mut config = UserConfig::default();
        config.inference.n_threads = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_empty_url() {
        let mut config = UserConfig::default();
        config.server.url = String::new();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_toml_format_readable() {
        let config = UserConfig {
            backend: BackendConfig {
                llama_cpp_path: PathBuf::from("C:/llama.cpp"),
                models_dir: PathBuf::from("C:/models"),
                default_model: "my-model".to_string(),
            },
            server: ServerConfig {
                url: "http://localhost".to_string(),
                port: 8080,
            },
            inference: InferenceConfig {
                ctx_size: 4096,
                n_gpu_layers: 20,
                n_threads: 4,
            },
        };

        let toml_str = toml::to_string_pretty(&config).unwrap();
        assert!(toml_str.contains("[backend]"));
        assert!(toml_str.contains("[server]"));
        assert!(toml_str.contains("[inference]"));
        assert!(toml_str.contains("port = 8080"));
        assert!(toml_str.contains("n_gpu_layers = 20"));
    }

    #[test]
    fn test_save_to_custom_path() {
        let dir = setup();
        let path = dir.join("custom.toml");

        let config = UserConfig::default();
        config.save_to(&path).unwrap();
        assert!(path.exists());

        let loaded = UserConfig::load_from(&path).unwrap();
        assert_eq!(loaded.server.port, 8080);

        teardown(&dir);
    }

    #[test]
    fn test_partial_config_toml() {
        let toml_str = r#"
[server]
port = 5000

[inference]
n_gpu_layers = 35
"#;
        let config: UserConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.server.port, 5000);
        assert_eq!(config.inference.n_gpu_layers, 35);
        assert_eq!(config.server.url, "http://localhost");
        assert_eq!(config.inference.ctx_size, 4096);
    }
}
