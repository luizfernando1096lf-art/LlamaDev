use crate::user_config::UserConfig;

#[derive(Debug, Clone)]
pub struct ConfigValidation {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Default for ConfigValidation {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigValidation {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    pub fn merge(&mut self, other: ConfigValidation) {
        self.errors.extend(other.errors);
        self.warnings.extend(other.warnings);
    }
}

pub struct ConfigValidator;

impl ConfigValidator {
    pub fn validate(config: &UserConfig) -> ConfigValidation {
        let mut result = ConfigValidation::new();
        Self::validate_backend(config, &mut result);
        Self::validate_server(config, &mut result);
        Self::validate_inference(config, &mut result);
        result
    }

    fn validate_backend(config: &UserConfig, result: &mut ConfigValidation) {
        let path = &config.backend.llama_cpp_path;
        if path.as_os_str().is_empty() {
            result.errors.push("Executable path is empty".to_string());
        } else if !path.exists() {
            result
                .errors
                .push(format!("Executable not found: {}", path.display()));
        }

        let models_dir = &config.backend.models_dir;
        if models_dir.as_os_str().is_empty() {
            result
                .errors
                .push("Models directory path is empty".to_string());
        } else if !models_dir.exists() {
            result.errors.push(format!(
                "Models directory not found: {}",
                models_dir.display()
            ));
        } else if !models_dir.is_dir() {
            result.errors.push(format!(
                "Models path is not a directory: {}",
                models_dir.display()
            ));
        }

        if !config.backend.default_model.is_empty() {
            let model_path = models_dir.join(&config.backend.default_model);
            if !model_path.exists() {
                result
                    .warnings
                    .push(format!("Model file not found: {}", model_path.display()));
            }
        } else {
            result
                .warnings
                .push("No default model configured".to_string());
        }
    }

    fn validate_server(config: &UserConfig, result: &mut ConfigValidation) {
        if config.server.port == 0 {
            result
                .errors
                .push("Port must be greater than 0".to_string());
        }

        if config.server.url.is_empty() {
            result.errors.push("Server URL is empty".to_string());
        }
    }

    fn validate_inference(config: &UserConfig, result: &mut ConfigValidation) {
        if config.inference.ctx_size == 0 {
            result
                .errors
                .push("Context size must be greater than 0".to_string());
        }

        if config.inference.n_threads == 0 {
            result
                .errors
                .push("Number of threads must be greater than 0".to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user_config::{BackendConfig, InferenceConfig, ServerConfig};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn setup() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "llamadev_config_validator_test_{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(dir.join("models")).unwrap();
        fs::write(dir.join("models").join("test.gguf"), "fake").unwrap();
        fs::write(dir.join("llama-server.exe"), "fake").unwrap();
        dir
    }

    fn teardown(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    fn make_valid_config(dir: &Path) -> UserConfig {
        UserConfig {
            backend: BackendConfig {
                llama_cpp_path: dir.join("llama-server.exe"),
                models_dir: dir.join("models"),
                default_model: "test.gguf".to_string(),
            },
            server: ServerConfig {
                url: "http://localhost".to_string(),
                port: 8080,
            },
            inference: InferenceConfig {
                ctx_size: 4096,
                n_gpu_layers: 0,
                n_threads: 4,
            },
        }
    }

    #[test]
    fn test_valid_config() {
        let dir = setup();
        let config = make_valid_config(&dir);
        let result = ConfigValidator::validate(&config);
        assert!(result.is_valid());
        assert!(!result.has_warnings());
        teardown(&dir);
    }

    #[test]
    fn test_executable_not_found() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.backend.llama_cpp_path = dir.join("nonexistent.exe");
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(
            result
                .errors
                .iter()
                .any(|e| e.contains("Executable not found"))
        );
        teardown(&dir);
    }

    #[test]
    fn test_models_dir_not_found() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.backend.models_dir = dir.join("no_such_dir");
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(
            result
                .errors
                .iter()
                .any(|e| e.contains("Models directory not found"))
        );
        teardown(&dir);
    }

    #[test]
    fn test_models_dir_is_file() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.backend.models_dir = dir.join("llama-server.exe");
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(result.errors.iter().any(|e| e.contains("not a directory")));
        teardown(&dir);
    }

    #[test]
    fn test_model_file_not_found_warning() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.backend.default_model = "missing.gguf".to_string();
        let result = ConfigValidator::validate(&config);
        assert!(result.is_valid());
        assert!(result.has_warnings());
        assert!(
            result
                .warnings
                .iter()
                .any(|w| w.contains("Model file not found"))
        );
        teardown(&dir);
    }

    #[test]
    fn test_no_model_configured_warning() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.backend.default_model = String::new();
        let result = ConfigValidator::validate(&config);
        assert!(result.is_valid());
        assert!(
            result
                .warnings
                .iter()
                .any(|w| w.contains("No default model"))
        );
        teardown(&dir);
    }

    #[test]
    fn test_port_zero() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.server.port = 0;
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(result.errors.iter().any(|e| e.contains("Port")));
        teardown(&dir);
    }

    #[test]
    fn test_ctx_size_zero() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.inference.ctx_size = 0;
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(result.errors.iter().any(|e| e.contains("Context size")));
        teardown(&dir);
    }

    #[test]
    fn test_threads_zero() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.inference.n_threads = 0;
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(result.errors.iter().any(|e| e.contains("threads")));
        teardown(&dir);
    }

    #[test]
    fn test_empty_url() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.server.url = String::new();
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(result.errors.iter().any(|e| e.contains("URL")));
        teardown(&dir);
    }

    #[test]
    fn test_multiple_errors() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.server.port = 0;
        config.inference.ctx_size = 0;
        config.inference.n_threads = 0;
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(result.errors.len() >= 3);
        teardown(&dir);
    }

    #[test]
    fn test_errors_and_warnings_combined() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.server.port = 0;
        config.backend.default_model = "missing.gguf".to_string();
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(result.has_warnings());
        teardown(&dir);
    }

    #[test]
    fn test_empty_executable_path() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.backend.llama_cpp_path = PathBuf::new();
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(
            result
                .errors
                .iter()
                .any(|e| e.contains("Executable path is empty"))
        );
        teardown(&dir);
    }

    #[test]
    fn test_empty_models_dir_path() {
        let dir = setup();
        let mut config = make_valid_config(&dir);
        config.backend.models_dir = PathBuf::new();
        let result = ConfigValidator::validate(&config);
        assert!(!result.is_valid());
        assert!(
            result
                .errors
                .iter()
                .any(|e| e.contains("Models directory path is empty"))
        );
        teardown(&dir);
    }

    #[test]
    fn test_config_validation_merge() {
        let mut v1 = ConfigValidation::new();
        v1.errors.push("e1".to_string());
        let mut v2 = ConfigValidation::new();
        v2.warnings.push("w1".to_string());
        v1.merge(v2);
        assert_eq!(v1.errors.len(), 1);
        assert_eq!(v1.warnings.len(), 1);
    }
}
