use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorConfig {
    pub base_url: String,
    pub model: String,
    pub timeout_secs: u64,
}

impl Default for ConnectorConfig {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:8080".to_string(),
            model: "default".to_string(),
            timeout_secs: 30,
        }
    }
}

impl ConnectorConfig {
    pub fn timeout(&self) -> Duration {
        Duration::from_secs(self.timeout_secs)
    }

    pub fn validate_base_url(url: &str) -> anyhow::Result<()> {
        if url.is_empty() {
            anyhow::bail!("base_url is empty");
        }
        if url.len() > 2048 {
            anyhow::bail!("base_url too long");
        }
        let lower = url.to_lowercase();
        if !lower.starts_with("http://") && !lower.starts_with("https://") {
            anyhow::bail!("base_url must start with http:// or https://");
        }
        if url.contains(' ') || url.contains('?') || url.contains('#') {
            anyhow::bail!("base_url contains invalid characters");
        }
        // Basic host validation — no spaces, control chars
        if url.chars().any(|c| c.is_control()) {
            anyhow::bail!("base_url contains control characters");
        }
        // Block userinfo (@), cloud metadata and wildcard binds; localhost stays allowed
        let host_part = lower
            .split("://")
            .nth(1)
            .unwrap_or("")
            .split(['/', ':', '?', '#'])
            .next()
            .unwrap_or("");
        if host_part.contains('@') {
            anyhow::bail!("base_url userinfo not allowed");
        }
        if host_part == "169.254.169.254"
            || host_part == "0.0.0.0"
            || host_part == "[::]"
            || host_part == "0x7f.0.0.1"
            || host_part == "2130706433"
        {
            anyhow::bail!("base_url host not allowed");
        }
        Ok(())
    }

    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Ok(Self::default());
        }
        let meta = std::fs::metadata(path)?;
        if meta.len() > 64 * 1024 {
            anyhow::bail!("config file too large ({} bytes)", meta.len());
        }
        let content = std::fs::read_to_string(path)?;
        let config: ConnectorConfig = serde_json::from_str(&content)?;
        Self::validate_base_url(&config.base_url)?;
        Ok(config)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        Self::validate_base_url(&self.base_url)?;
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        if content.len() > 64 * 1024 {
            anyhow::bail!("config content too large");
        }
        // Atomic write; always clean up the temp file on failure.
        let tmp = path.with_extension("tmp");
        if let Err(e) = std::fs::write(&tmp, &content) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e.into());
        }
        if let Err(rename_err) = std::fs::rename(&tmp, path) {
            let _ = std::fs::remove_file(&tmp);
            std::fs::write(path, &content).map_err(|write_err| {
                anyhow::anyhow!(
                    "Failed to save config to '{}': rename failed ({}), write failed ({})",
                    path.display(),
                    rename_err,
                    write_err
                )
            })?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Option<ResponseMessage>,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: Option<String>,
}

pub struct LlamaClient {
    http: reqwest::Client,
    config: ConnectorConfig,
}

impl LlamaClient {
    pub fn new(config: ConnectorConfig) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(config.timeout())
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to create HTTP client: {}", e))?;

        Ok(Self { http, config })
    }

    pub async fn ping(&self) -> anyhow::Result<()> {
        ConnectorConfig::validate_base_url(&self.config.base_url)?;
        let base = self.config.base_url.trim_end_matches('/');
        let url = format!("{}/health", base);
        let response = self.http.get(&url).send().await?;

        if response.status().is_success() {
            Ok(())
        } else {
            anyhow::bail!("Server returned status: {}", response.status())
        }
    }

    pub async fn complete(&self, messages: Vec<(String, String)>) -> anyhow::Result<String> {
        let msgs: Vec<Message> = messages
            .into_iter()
            .map(|(role, content)| Message { role, content })
            .collect();

        let request = ChatRequest {
            model: self.config.model.clone(),
            messages: msgs,
            temperature: 0.7,
            max_tokens: None,
        };

        ConnectorConfig::validate_base_url(&self.config.base_url)?;
        let base = self.config.base_url.trim_end_matches('/');
        let url = format!("{}/v1/chat/completions", base);

        let response = self
            .http
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Request failed: {}", e))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            // Truncate body to avoid leaking large secrets (char-safe for UTF-8)
            let truncated: String = body.chars().take(1024).collect();
            anyhow::bail!("HTTP {}: {}", status, truncated);
        }

        let chat_response: ChatResponse = response
            .json()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to parse response: {}", e))?;

        let content = chat_response
            .choices
            .first()
            .and_then(|c| c.message.as_ref())
            .and_then(|m| m.content.clone())
            .unwrap_or_default();

        Ok(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_config_default() {
        let config = ConnectorConfig::default();
        assert_eq!(config.base_url, "http://localhost:8080");
        assert_eq!(config.model, "default");
        assert_eq!(config.timeout_secs, 30);
    }

    #[test]
    fn test_config_timeout() {
        let config = ConnectorConfig {
            timeout_secs: 60,
            ..Default::default()
        };
        assert_eq!(config.timeout(), Duration::from_secs(60));
    }

    #[test]
    fn test_config_save_and_load() {
        let dir = std::env::temp_dir().join("llamadev_test_config");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("model.json");

        let config = ConnectorConfig {
            base_url: "http://192.168.1.100:5000".to_string(),
            model: "llama-3-8b".to_string(),
            timeout_secs: 45,
        };

        config.save(&path).unwrap();
        let loaded = ConnectorConfig::load(&path).unwrap();

        assert_eq!(loaded.base_url, config.base_url);
        assert_eq!(loaded.model, config.model);
        assert_eq!(loaded.timeout_secs, config.timeout_secs);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_config_load_nonexistent_returns_default() {
        let config = ConnectorConfig::load("/nonexistent/path.json").unwrap();
        assert_eq!(config.base_url, "http://localhost:8080");
    }
}
