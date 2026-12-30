use std::collections::HashMap;

use crate::model_profiles::ModelProfile;
use crate::user_config::UserConfig;

pub struct CommandBuilder;

impl CommandBuilder {
    pub fn build_from_profile_and_settings(
        profile: &ModelProfile,
        settings: &HashMap<String, String>,
    ) -> Vec<String> {
        let mut cmd = Vec::new();

        let exe = profile
            .backend
            .llama_cpp_path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_else(|| "llama-server".to_string());

        cmd.push(exe);

        if !profile.backend.default_model.is_empty() {
            let model_path = if profile
                .backend
                .default_model
                .contains(std::path::MAIN_SEPARATOR)
                || profile.backend.default_model.contains('/')
            {
                profile.backend.default_model.clone()
            } else {
                profile
                    .backend
                    .models_dir
                    .join(&profile.backend.default_model)
                    .to_string_lossy()
                    .into_owned()
            };
            cmd.push("--model".to_string());
            cmd.push(model_path);
        }

        cmd.push("--host".to_string());
        cmd.push(profile.server.url.clone());

        cmd.push("--port".to_string());
        cmd.push(profile.server.port.to_string());

        cmd.push("--ctx-size".to_string());
        cmd.push(profile.inference.ctx_size.to_string());

        cmd.push("--n-gpu-layers".to_string());
        cmd.push(profile.inference.n_gpu_layers.to_string());

        cmd.push("--threads".to_string());
        cmd.push(profile.inference.n_threads.to_string());

        let base_keys: Vec<&str> = vec![
            "--model",
            "--host",
            "--port",
            "--ctx-size",
            "--n-gpu-layers",
            "--threads",
        ];

        let mut sorted: Vec<_> = settings.iter().collect();
        sorted.sort_by_key(|(k, _)| k.as_str());

        for (key, value) in sorted {
            if base_keys.contains(&key.as_str()) {
                continue;
            }
            if value.is_empty() || value.len() > 4096 {
                continue;
            }
            // Allowlist flag format; reject shell metachars/control in key and value
            let key_ok = key.len() >= 3
                && key.len() <= 64
                && key.starts_with("--")
                && key[2..]
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            if !key_ok {
                continue;
            }
            if value
                .chars()
                .any(|c| c.is_control() || matches!(c, ';' | '&' | '|' | '`' | '$' | '\n' | '\r'))
            {
                continue;
            }
            cmd.push(key.clone());
            cmd.push(value.clone());
        }

        cmd
    }

    pub fn build_from_profile_and_settings_string(
        profile: &ModelProfile,
        settings: &HashMap<String, String>,
    ) -> String {
        let mut parts = Self::build_from_profile_and_settings(profile, settings);

        let full_path = profile.backend.llama_cpp_path.to_string_lossy();
        if full_path.contains(' ') {
            parts[0] = format!("\"{}\"", full_path);
        }

        parts
            .iter()
            .map(|p| {
                if p.contains(' ') && !p.starts_with('"') {
                    format!("\"{}\"", p.replace('"', "\\\""))
                } else {
                    p.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn build_llama_command(config: &UserConfig) -> Vec<String> {
        let mut cmd = Vec::new();

        let exe = config
            .backend
            .llama_cpp_path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_else(|| "llama-server".to_string());

        cmd.push(exe);

        if !config.backend.default_model.is_empty() {
            let model_path = config
                .backend
                .models_dir
                .join(&config.backend.default_model);
            cmd.push("--model".to_string());
            cmd.push(model_path.to_string_lossy().into_owned());
        }

        cmd.push("--host".to_string());
        cmd.push(config.server.url.clone());

        cmd.push("--port".to_string());
        cmd.push(config.server.port.to_string());

        cmd.push("--ctx-size".to_string());
        cmd.push(config.inference.ctx_size.to_string());

        cmd.push("--n-gpu-layers".to_string());
        cmd.push(config.inference.n_gpu_layers.to_string());

        cmd.push("--threads".to_string());
        cmd.push(config.inference.n_threads.to_string());

        cmd
    }

    pub fn build_llama_command_string(config: &UserConfig) -> String {
        let mut parts = Self::build_llama_command(config);

        let full_path = config.backend.llama_cpp_path.to_string_lossy();
        if full_path.contains(' ') {
            parts[0] = format!("\"{}\"", full_path);
        }

        parts
            .iter()
            .map(|p| {
                if p.contains(' ') && !p.starts_with('"') {
                    format!("\"{}\"", p.replace('"', "\\\""))
                } else {
                    p.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user_config::{BackendConfig, InferenceConfig, ServerConfig};
    use std::path::PathBuf;

    fn make_config() -> UserConfig {
        UserConfig {
            backend: BackendConfig {
                llama_cpp_path: PathBuf::from("C:/llama.cpp/llama-server.exe"),
                models_dir: PathBuf::from("C:/models"),
                default_model: "codellama-7b.Q4_K_M.gguf".to_string(),
            },
            server: ServerConfig {
                url: "http://localhost".to_string(),
                port: 8080,
            },
            inference: InferenceConfig {
                ctx_size: 4096,
                n_gpu_layers: 35,
                n_threads: 8,
            },
        }
    }

    fn make_profile() -> ModelProfile {
        ModelProfile {
            name: "test".to_string(),
            backend: BackendConfig {
                llama_cpp_path: PathBuf::from("C:/llama.cpp/llama-server.exe"),
                models_dir: PathBuf::from("C:/models"),
                default_model: "codellama-7b.Q4_K_M.gguf".to_string(),
            },
            server: ServerConfig {
                url: "http://localhost".to_string(),
                port: 8080,
            },
            inference: InferenceConfig {
                ctx_size: 4096,
                n_gpu_layers: 35,
                n_threads: 8,
            },
        }
    }

    #[test]
    fn test_build_command_vector() {
        let cmd = CommandBuilder::build_llama_command(&make_config());
        assert_eq!(cmd[0], "llama-server.exe");
        assert_eq!(cmd[1], "--model");
        assert!(cmd[2].ends_with("codellama-7b.Q4_K_M.gguf"));
        assert_eq!(cmd[3], "--host");
        assert_eq!(cmd[4], "http://localhost");
        assert_eq!(cmd[5], "--port");
        assert_eq!(cmd[6], "8080");
        assert_eq!(cmd[7], "--ctx-size");
        assert_eq!(cmd[8], "4096");
        assert_eq!(cmd[9], "--n-gpu-layers");
        assert_eq!(cmd[10], "35");
        assert_eq!(cmd[11], "--threads");
        assert_eq!(cmd[12], "8");
        assert_eq!(cmd.len(), 13);
    }

    #[test]
    fn test_build_command_string() {
        let s = CommandBuilder::build_llama_command_string(&make_config());
        assert!(s.starts_with("llama-server.exe"));
        assert!(s.contains("--model"));
        assert!(s.contains("--port 8080"));
        assert!(s.contains("--ctx-size 4096"));
        assert!(s.contains("--n-gpu-layers 35"));
        assert!(s.contains("--threads 8"));
    }

    #[test]
    fn test_no_model_when_empty() {
        let mut config = make_config();
        config.backend.default_model = String::new();
        let cmd = CommandBuilder::build_llama_command(&config);
        assert!(!cmd.contains(&"--model".to_string()));
    }

    #[test]
    fn test_model_path_combines_dir_and_name() {
        let mut config = make_config();
        config.backend.models_dir = PathBuf::from("/opt/models");
        config.backend.default_model = "test.gguf".to_string();
        let cmd = CommandBuilder::build_llama_command(&config);
        assert!(cmd.contains(&"--model".to_string()));
        let model_idx = cmd.iter().position(|x| x == "--model").unwrap();
        assert!(cmd[model_idx + 1].ends_with("test.gguf"));
    }

    #[test]
    fn test_default_exe_name() {
        let mut config = make_config();
        config.backend.llama_cpp_path = PathBuf::from("llama-server");
        let cmd = CommandBuilder::build_llama_command(&config);
        assert_eq!(cmd[0], "llama-server");
    }

    #[test]
    fn test_path_with_spaces_quoted() {
        let mut config = make_config();
        config.backend.llama_cpp_path = PathBuf::from("C:/Program Files/llama/llama-server.exe");
        let s = CommandBuilder::build_llama_command_string(&config);
        assert!(s.starts_with("\""));
        assert!(s.contains("llama-server.exe"));
    }

    #[test]
    fn test_all_flags_present() {
        let cmd = CommandBuilder::build_llama_command(&make_config());
        let flags: Vec<&str> = cmd
            .iter()
            .filter(|x| x.starts_with("--"))
            .map(|x| x.as_str())
            .collect();
        assert_eq!(
            flags,
            vec![
                "--model",
                "--host",
                "--port",
                "--ctx-size",
                "--n-gpu-layers",
                "--threads"
            ]
        );
    }

    #[test]
    fn test_build_from_profile_base() {
        let profile = make_profile();
        let settings = HashMap::new();
        let cmd = CommandBuilder::build_from_profile_and_settings(&profile, &settings);
        assert_eq!(cmd[0], "llama-server.exe");
        assert!(cmd.contains(&"--model".to_string()));
        assert!(cmd.contains(&"--host".to_string()));
        assert!(cmd.contains(&"--port".to_string()));
        assert!(cmd.contains(&"--ctx-size".to_string()));
        assert!(cmd.contains(&"--n-gpu-layers".to_string()));
        assert!(cmd.contains(&"--threads".to_string()));
    }

    #[test]
    fn test_build_from_profile_with_settings() {
        let profile = make_profile();
        let mut settings = HashMap::new();
        settings.insert("--temp".to_string(), "0.7".to_string());
        settings.insert("--top-k".to_string(), "40".to_string());
        settings.insert("--flash-attn".to_string(), "on".to_string());
        let cmd = CommandBuilder::build_from_profile_and_settings(&profile, &settings);
        assert!(cmd.contains(&"--temp".to_string()));
        assert!(cmd.contains(&"0.7".to_string()));
        assert!(cmd.contains(&"--top-k".to_string()));
        assert!(cmd.contains(&"40".to_string()));
        assert!(cmd.contains(&"--flash-attn".to_string()));
        assert!(cmd.contains(&"on".to_string()));
    }

    #[test]
    fn test_build_from_profile_skips_empty_values() {
        let profile = make_profile();
        let mut settings = HashMap::new();
        settings.insert("--temp".to_string(), "0.7".to_string());
        settings.insert("--grammar".to_string(), String::new());
        let cmd = CommandBuilder::build_from_profile_and_settings(&profile, &settings);
        assert!(cmd.contains(&"--temp".to_string()));
        assert!(!cmd.contains(&"--grammar".to_string()));
    }

    #[test]
    fn test_build_from_profile_sorted() {
        let profile = make_profile();
        let mut settings = HashMap::new();
        settings.insert("--z-param".to_string(), "1".to_string());
        settings.insert("--a-param".to_string(), "2".to_string());
        settings.insert("--m-param".to_string(), "3".to_string());
        let cmd = CommandBuilder::build_from_profile_and_settings(&profile, &settings);
        let a_idx = cmd.iter().position(|x| x == "--a-param").unwrap();
        let m_idx = cmd.iter().position(|x| x == "--m-param").unwrap();
        let z_idx = cmd.iter().position(|x| x == "--z-param").unwrap();
        assert!(a_idx < m_idx);
        assert!(m_idx < z_idx);
    }

    #[test]
    fn test_build_from_profile_string() {
        let profile = make_profile();
        let mut settings = HashMap::new();
        settings.insert("--temp".to_string(), "0.7".to_string());
        let s = CommandBuilder::build_from_profile_and_settings_string(&profile, &settings);
        assert!(s.contains("--temp 0.7"));
        assert!(s.contains("--port 8080"));
    }
}
