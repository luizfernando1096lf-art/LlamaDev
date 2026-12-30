use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub object: String,
    #[serde(default)]
    pub created: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
struct ModelsResponse {
    data: Vec<ModelInfo>,
}

#[derive(Debug, Clone)]
pub struct ModelCapabilities {
    pub models: Vec<ModelInfo>,
    pub max_context_size: usize,
    pub supports_streaming: bool,
}

impl ModelCapabilities {
    pub async fn detect(client: &reqwest::Client, endpoint: &str) -> anyhow::Result<Self> {
        crate::client::ConnectorConfig::validate_base_url(endpoint)?;
        let url = format!("{}/v1/models", endpoint.trim_end_matches('/'));

        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to fetch models: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            let truncated: String = body.chars().take(1024).collect();
            anyhow::bail!("HTTP {}: {}", status, truncated);
        }

        let models_response: ModelsResponse = response
            .json()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to parse models response: {}", e))?;

        let max_context = Self::estimate_max_context(&models_response.data);

        Ok(Self {
            models: models_response.data,
            max_context_size: max_context,
            supports_streaming: true,
        })
    }

    fn estimate_max_context(models: &[ModelInfo]) -> usize {
        for model in models {
            let lower = model.id.to_lowercase();
            if lower.contains("70b") || lower.contains("70B") {
                return 32768;
            }
            if lower.contains("34b") || lower.contains("34B") {
                return 16384;
            }
            if lower.contains("13b") || lower.contains("13B") {
                return 8192;
            }
            if lower.contains("7b") || lower.contains("7B") {
                return 4096;
            }
            if lower.contains("3b") || lower.contains("3B") {
                return 2048;
            }
        }
        4096
    }

    pub fn get_model_names(&self) -> Vec<String> {
        self.models.iter().map(|m| m.id.clone()).collect()
    }

    pub fn find_model(&self, name: &str) -> Option<&ModelInfo> {
        self.models.iter().find(|m| m.id == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_context_estimation_70b() {
        let models = vec![ModelInfo {
            id: "llama-3-70b-instruct".to_string(),
            object: "model".to_string(),
            created: None,
        }];
        assert_eq!(ModelCapabilities::estimate_max_context(&models), 32768);
    }

    #[test]
    fn test_max_context_estimation_7b() {
        let models = vec![ModelInfo {
            id: "codellama-7b".to_string(),
            object: "model".to_string(),
            created: None,
        }];
        assert_eq!(ModelCapabilities::estimate_max_context(&models), 4096);
    }

    #[test]
    fn test_max_context_estimation_unknown_model() {
        let models = vec![ModelInfo {
            id: "custom-model".to_string(),
            object: "model".to_string(),
            created: None,
        }];
        assert_eq!(ModelCapabilities::estimate_max_context(&models), 4096);
    }

    #[test]
    fn test_max_context_estimation_empty() {
        assert_eq!(ModelCapabilities::estimate_max_context(&[]), 4096);
    }

    #[test]
    fn test_find_model() {
        let caps = ModelCapabilities {
            models: vec![
                ModelInfo {
                    id: "model-a".to_string(),
                    object: "model".to_string(),
                    created: None,
                },
                ModelInfo {
                    id: "model-b".to_string(),
                    object: "model".to_string(),
                    created: None,
                },
            ],
            max_context_size: 4096,
            supports_streaming: true,
        };
        assert!(caps.find_model("model-a").is_some());
        assert!(caps.find_model("model-c").is_none());
    }

    #[test]
    fn test_get_model_names() {
        let caps = ModelCapabilities {
            models: vec![
                ModelInfo {
                    id: "a".to_string(),
                    object: "model".to_string(),
                    created: None,
                },
                ModelInfo {
                    id: "b".to_string(),
                    object: "model".to_string(),
                    created: None,
                },
            ],
            max_context_size: 4096,
            supports_streaming: true,
        };
        assert_eq!(caps.get_model_names(), vec!["a", "b"]);
    }
}
