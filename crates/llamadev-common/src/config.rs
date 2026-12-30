use crate::error::{LlamaDevError, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub project: ProjectConfig,
    pub model: ModelConfig,
    pub context: ContextConfig,
    pub build: BuildConfig,
    pub memory: MemoryConfig,
    pub ui: UiConfig,
    #[serde(default)]
    pub plugins: PluginConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub root_path: PathBuf,
    #[serde(default)]
    pub auto_save: bool,
    #[serde(default = "default_max_undo")]
    pub max_undo: usize,
}

fn default_max_undo() -> usize {
    10
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            root_path: PathBuf::new(),
            auto_save: true,
            max_undo: 10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub name: String,
    pub endpoint: String,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    #[serde(default)]
    pub streaming: bool,
}

fn default_max_tokens() -> u32 {
    4096
}

fn default_temperature() -> f32 {
    0.7
}

fn default_timeout_ms() -> u64 {
    30_000
}

fn default_max_retries() -> u32 {
    3
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            endpoint: "http://localhost:8080".to_string(),
            max_tokens: 4096,
            temperature: 0.7,
            timeout_ms: 30_000,
            max_retries: 3,
            streaming: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextConfig {
    #[serde(default = "default_max_context_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_max_files")]
    pub max_files: usize,
    #[serde(default = "default_include_recent")]
    pub include_recent_files: usize,
    #[serde(default)]
    pub use_semantic_search: bool,
    #[serde(default = "default_min_relevance")]
    pub min_relevance_score: f64,
}

fn default_max_context_tokens() -> u32 {
    8192
}

fn default_max_files() -> usize {
    20
}

fn default_include_recent() -> usize {
    5
}

fn default_min_relevance() -> f64 {
    0.3
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            max_tokens: 8192,
            max_files: 20,
            include_recent_files: 5,
            use_semantic_search: false,
            min_relevance_score: 0.3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    #[serde(default = "default_auto_build")]
    pub auto_build: bool,
    #[serde(default = "default_max_fix_attempts")]
    pub max_fix_attempts: u32,
    #[serde(default = "default_build_timeout_ms")]
    pub timeout_ms: u64,
    pub custom_command: Option<String>,
    #[serde(default)]
    pub pre_build_hooks: Vec<String>,
    #[serde(default)]
    pub post_build_hooks: Vec<String>,
}

fn default_auto_build() -> bool {
    true
}

fn default_max_fix_attempts() -> u32 {
    3
}

fn default_build_timeout_ms() -> u64 {
    120_000
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            auto_build: true,
            max_fix_attempts: 3,
            timeout_ms: 120_000,
            custom_command: None,
            pre_build_hooks: Vec::new(),
            post_build_hooks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryConfig {
    #[serde(default = "default_enable_memory")]
    pub enabled: bool,
    #[serde(default = "default_memory_max_messages")]
    pub max_messages_per_session: usize,
    #[serde(default = "default_memory_summary_threshold")]
    pub summary_threshold: usize,
    #[serde(default)]
    pub persist_project_facts: bool,
}

fn default_enable_memory() -> bool {
    true
}

fn default_memory_max_messages() -> usize {
    100
}

fn default_memory_summary_threshold() -> usize {
    50
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_messages_per_session: 100,
            summary_threshold: 50,
            persist_project_facts: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub show_line_numbers: bool,
    #[serde(default = "default_font_size")]
    pub font_size: u32,
    #[serde(default)]
    pub compact_mode: bool,
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_font_size() -> u32 {
    14
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            show_line_numbers: false,
            font_size: 14,
            compact_mode: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginConfig {
    #[serde(default)]
    pub enabled: Vec<String>,
    #[serde(default)]
    pub disabled: Vec<String>,
}

impl AppConfig {
    pub fn load(project_path: &Path) -> Result<Self> {
        let canonical_project = project_path
            .canonicalize()
            .unwrap_or_else(|_| project_path.to_path_buf());
        let config_dir = canonical_project.join(".llamadev");
        if !config_dir.starts_with(&canonical_project) {
            return Err(LlamaDevError::Config("Invalid project path".to_string()));
        }
        let config_file = config_dir.join("config.json");

        if config_file.exists() {
            let meta = std::fs::metadata(&config_file)?;
            if meta.len() > 1024 * 1024 {
                return Err(LlamaDevError::Config("Config file too large".to_string()));
            }
            let content = std::fs::read_to_string(&config_file)?;
            let config: AppConfig = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            Ok(AppConfig::default_with_project(&canonical_project))
        }
    }

    pub fn default_with_project(project_path: &Path) -> Self {
        let name = project_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project")
            .to_string();

        Self {
            project: ProjectConfig {
                name,
                root_path: project_path.to_path_buf(),
                ..Default::default()
            },
            model: ModelConfig::default(),
            context: ContextConfig::default(),
            build: BuildConfig::default(),
            memory: MemoryConfig::default(),
            ui: UiConfig::default(),
            plugins: PluginConfig::default(),
        }
    }

    pub fn save(&self, project_path: &Path) -> Result<()> {
        let canonical_project = project_path
            .canonicalize()
            .unwrap_or_else(|_| project_path.to_path_buf());
        let config_dir = canonical_project.join(".llamadev");
        if !config_dir.starts_with(&canonical_project) {
            return Err(LlamaDevError::Config("Invalid project path".to_string()));
        }
        std::fs::create_dir_all(&config_dir)?;

        let config_file = config_dir.join("config.json");
        let content = serde_json::to_string_pretty(self)?;
        if content.len() > 1024 * 1024 {
            return Err(LlamaDevError::Config(
                "Config content too large".to_string(),
            ));
        }
        let tmp = config_dir.join(format!(".config.{}.tmp", std::process::id()));
        std::fs::write(&tmp, &content)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&tmp, &config_file)?;
        let _ = std::fs::remove_file(&tmp);
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if self.project.name.is_empty() {
            return Err(LlamaDevError::Config(
                "Project name cannot be empty".to_string(),
            ));
        }

        if self.model.name.is_empty() {
            return Err(LlamaDevError::Config(
                "Model name cannot be empty".to_string(),
            ));
        }

        if self.model.max_tokens == 0 {
            return Err(LlamaDevError::Config(
                "Max tokens must be greater than 0".to_string(),
            ));
        }

        if self.model.temperature < 0.0 || self.model.temperature > 2.0 {
            return Err(LlamaDevError::Config(
                "Temperature must be between 0.0 and 2.0".to_string(),
            ));
        }

        if self.context.max_tokens == 0 {
            return Err(LlamaDevError::Config(
                "Context max tokens must be greater than 0".to_string(),
            ));
        }

        if self.build.max_fix_attempts == 0 {
            return Err(LlamaDevError::Config(
                "Max fix attempts must be greater than 0".to_string(),
            ));
        }

        if self.build.max_fix_attempts > 20 {
            return Err(LlamaDevError::Config(
                "Max fix attempts must be <= 20".to_string(),
            ));
        }

        if self.context.max_files == 0 || self.context.max_files > 1000 {
            return Err(LlamaDevError::Config(
                "Context max_files must be 1..1000".to_string(),
            ));
        }

        if self.context.max_tokens > 100_000 {
            return Err(LlamaDevError::Config(
                "Context max_tokens must be <= 100000".to_string(),
            ));
        }

        if self.model.max_tokens > 100_000 {
            return Err(LlamaDevError::Config(
                "Model max_tokens must be <= 100000".to_string(),
            ));
        }

        if self.model.timeout_ms > 600_000 {
            return Err(LlamaDevError::Config(
                "Timeout must be <= 600000 ms".to_string(),
            ));
        }

        if self.model.max_retries > 10 {
            return Err(LlamaDevError::Config(
                "Max retries must be <= 10".to_string(),
            ));
        }

        for name in &self.plugins.enabled {
            if name.is_empty()
                || name.len() > 64
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                return Err(LlamaDevError::Config(format!(
                    "Invalid plugin name '{}'",
                    name
                )));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default_with_project(&PathBuf::from("/test/project"));
        assert_eq!(config.project.name, "project");
        assert_eq!(config.model.endpoint, "http://localhost:8080");
    }

    #[test]
    fn test_config_validation() {
        let mut config = AppConfig::default_with_project(&PathBuf::from("/test/project"));
        config.model.name = "test-model".to_string();
        assert!(config.validate().is_ok());

        config.model.temperature = 3.0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_serialization() {
        let config = AppConfig::default_with_project(&PathBuf::from("/test/project"));
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(config.project.name, deserialized.project.name);
    }
}
