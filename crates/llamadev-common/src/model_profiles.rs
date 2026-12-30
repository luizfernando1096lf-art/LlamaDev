use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

use crate::error::{LlamaDevError, Result};
use crate::user_config::{BackendConfig, InferenceConfig, ServerConfig, UserConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProfile {
    pub name: String,
    pub backend: BackendConfig,
    pub server: ServerConfig,
    pub inference: InferenceConfig,
}

impl ModelProfile {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            backend: BackendConfig::default(),
            server: ServerConfig::default(),
            inference: InferenceConfig::default(),
        }
    }

    pub fn to_user_config(&self) -> UserConfig {
        UserConfig {
            backend: self.backend.clone(),
            server: self.server.clone(),
            inference: self.inference.clone(),
        }
    }

    pub fn from_user_config(name: impl Into<String>, config: &UserConfig) -> Self {
        Self {
            name: name.into(),
            backend: config.backend.clone(),
            server: config.server.clone(),
            inference: config.inference.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileStore {
    profiles: HashMap<String, ModelProfile>,
    active: Option<String>,
}

impl ProfileStore {
    pub fn new() -> Self {
        Self {
            profiles: HashMap::new(),
            active: None,
        }
    }

    pub fn create(&mut self, profile: ModelProfile) -> Result<()> {
        if profile.name.is_empty() {
            return Err(LlamaDevError::Config(
                "Profile name cannot be empty".to_string(),
            ));
        }
        if self.profiles.contains_key(&profile.name) {
            return Err(LlamaDevError::Config(format!(
                "Profile '{}' already exists",
                profile.name
            )));
        }
        self.profiles.insert(profile.name.clone(), profile);
        Ok(())
    }

    pub fn edit(&mut self, name: &str, profile: ModelProfile) -> Result<()> {
        if !self.profiles.contains_key(name) {
            return Err(LlamaDevError::Config(format!(
                "Profile '{}' not found",
                name
            )));
        }
        if name != profile.name && self.profiles.contains_key(&profile.name) {
            return Err(LlamaDevError::Config(format!(
                "Profile '{}' already exists",
                profile.name
            )));
        }

        let was_active = self.active.as_deref() == Some(name);
        let new_name = profile.name.clone();
        self.profiles.remove(name);
        self.profiles.insert(new_name.clone(), profile);

        if was_active {
            self.active = Some(new_name);
        }
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<ModelProfile> {
        let profile = self
            .profiles
            .remove(name)
            .ok_or_else(|| LlamaDevError::Config(format!("Profile '{}' not found", name)))?;

        if self.active.as_deref() == Some(name) {
            self.active = self.profiles.keys().next().cloned();
        }
        Ok(profile)
    }

    pub fn duplicate(&mut self, source_name: &str, new_name: &str) -> Result<()> {
        if new_name.is_empty() {
            return Err(LlamaDevError::Config(
                "New profile name cannot be empty".to_string(),
            ));
        }
        if self.profiles.contains_key(new_name) {
            return Err(LlamaDevError::Config(format!(
                "Profile '{}' already exists",
                new_name
            )));
        }

        let source = self
            .profiles
            .get(source_name)
            .ok_or_else(|| LlamaDevError::Config(format!("Profile '{}' not found", source_name)))?
            .clone();

        let mut dup = source;
        dup.name = new_name.to_string();
        self.profiles.insert(new_name.to_string(), dup);
        Ok(())
    }

    pub fn set_active(&mut self, name: &str) -> Result<()> {
        if !self.profiles.contains_key(name) {
            return Err(LlamaDevError::Config(format!(
                "Profile '{}' not found",
                name
            )));
        }
        self.active = Some(name.to_string());
        Ok(())
    }

    pub fn active_name(&self) -> Option<&str> {
        self.active.as_deref()
    }

    pub fn active(&self) -> Option<&ModelProfile> {
        self.active
            .as_deref()
            .and_then(|name| self.profiles.get(name))
    }

    pub fn get(&self, name: &str) -> Option<&ModelProfile> {
        self.profiles.get(name)
    }

    pub fn list(&self) -> Vec<&ModelProfile> {
        let mut profiles: Vec<&ModelProfile> = self.profiles.values().collect();
        profiles.sort_by(|a, b| a.name.cmp(&b.name));
        profiles
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.profiles.keys().map(|s| s.as_str()).collect();
        names.sort();
        names
    }

    pub fn count(&self) -> usize {
        self.profiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
    }

    pub fn load(config_path: &Path) -> Result<Self> {
        if !config_path.exists() {
            return Ok(Self::new());
        }
        let content = std::fs::read_to_string(config_path)?;
        let store: ProfileStore = toml::from_str(&content)
            .map_err(|e| LlamaDevError::Config(format!("Failed to parse profiles: {}", e)))?;
        Ok(store)
    }

    pub fn save(&self, config_path: &Path) -> Result<()> {
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| LlamaDevError::Config(format!("Failed to serialize profiles: {}", e)))?;
        std::fs::write(config_path, content)?;
        Ok(())
    }
}

impl Default for ProfileStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn setup() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("llamadev_profiles_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn teardown(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    fn make_profile(name: &str) -> ModelProfile {
        let mut p = ModelProfile::new(name);
        p.server.port = 8080;
        p
    }

    #[test]
    fn test_create_profile() {
        let mut store = ProfileStore::new();
        store.create(make_profile("fast")).unwrap();
        assert_eq!(store.count(), 1);
        assert!(store.get("fast").is_some());
    }

    #[test]
    fn test_create_duplicate_name() {
        let mut store = ProfileStore::new();
        store.create(make_profile("fast")).unwrap();
        let result = store.create(make_profile("fast"));
        assert!(result.is_err());
    }

    #[test]
    fn test_create_empty_name() {
        let mut store = ProfileStore::new();
        let result = store.create(make_profile(""));
        assert!(result.is_err());
    }

    #[test]
    fn test_edit_profile() {
        let mut store = ProfileStore::new();
        store.create(make_profile("fast")).unwrap();

        let mut edited = make_profile("fast");
        edited.server.port = 9090;
        store.edit("fast", edited).unwrap();

        assert_eq!(store.get("fast").unwrap().server.port, 9090);
    }

    #[test]
    fn test_edit_rename() {
        let mut store = ProfileStore::new();
        store.create(make_profile("fast")).unwrap();

        let mut edited = make_profile("slow");
        edited.server.port = 3000;
        store.edit("fast", edited).unwrap();

        assert!(store.get("fast").is_none());
        assert!(store.get("slow").is_some());
        assert_eq!(store.get("slow").unwrap().server.port, 3000);
    }

    #[test]
    fn test_edit_preserves_active() {
        let mut store = ProfileStore::new();
        store.create(make_profile("a")).unwrap();
        store.create(make_profile("b")).unwrap();
        store.set_active("a").unwrap();

        let mut edited = make_profile("a");
        edited.server.port = 1111;
        store.edit("a", edited).unwrap();

        assert_eq!(store.active_name(), Some("a"));
    }

    #[test]
    fn test_edit_not_found() {
        let mut store = ProfileStore::new();
        let result = store.edit("nope", make_profile("nope"));
        assert!(result.is_err());
    }

    #[test]
    fn test_edit_conflict() {
        let mut store = ProfileStore::new();
        store.create(make_profile("a")).unwrap();
        store.create(make_profile("b")).unwrap();

        let edited = make_profile("b");
        let result = store.edit("a", edited);
        assert!(result.is_err());
    }

    #[test]
    fn test_remove_profile() {
        let mut store = ProfileStore::new();
        store.create(make_profile("fast")).unwrap();
        let removed = store.remove("fast").unwrap();
        assert_eq!(removed.name, "fast");
        assert!(store.is_empty());
    }

    #[test]
    fn test_remove_not_found() {
        let mut store = ProfileStore::new();
        let result = store.remove("nope");
        assert!(result.is_err());
    }

    #[test]
    fn test_remove_active_resets() {
        let mut store = ProfileStore::new();
        store.create(make_profile("a")).unwrap();
        store.create(make_profile("b")).unwrap();
        store.set_active("a").unwrap();

        store.remove("a").unwrap();
        assert_eq!(store.active_name(), Some("b"));
    }

    #[test]
    fn test_remove_last_clears_active() {
        let mut store = ProfileStore::new();
        store.create(make_profile("only")).unwrap();
        store.set_active("only").unwrap();

        store.remove("only").unwrap();
        assert!(store.active_name().is_none());
    }

    #[test]
    fn test_duplicate_profile() {
        let mut store = ProfileStore::new();
        store.create(make_profile("fast")).unwrap();
        store.duplicate("fast", "fast_copy").unwrap();

        assert_eq!(store.count(), 2);
        assert!(store.get("fast_copy").is_some());
    }

    #[test]
    fn test_duplicate_not_found() {
        let mut store = ProfileStore::new();
        let result = store.duplicate("nope", "copy");
        assert!(result.is_err());
    }

    #[test]
    fn test_duplicate_conflict() {
        let mut store = ProfileStore::new();
        store.create(make_profile("a")).unwrap();
        store.create(make_profile("b")).unwrap();
        let result = store.duplicate("a", "b");
        assert!(result.is_err());
    }

    #[test]
    fn test_duplicate_empty_name() {
        let mut store = ProfileStore::new();
        store.create(make_profile("a")).unwrap();
        let result = store.duplicate("a", "");
        assert!(result.is_err());
    }

    #[test]
    fn test_set_active() {
        let mut store = ProfileStore::new();
        store.create(make_profile("a")).unwrap();
        store.create(make_profile("b")).unwrap();
        store.set_active("b").unwrap();
        assert_eq!(store.active_name(), Some("b"));
    }

    #[test]
    fn test_set_active_not_found() {
        let mut store = ProfileStore::new();
        let result = store.set_active("nope");
        assert!(result.is_err());
    }

    #[test]
    fn test_active_returns_profile() {
        let mut store = ProfileStore::new();
        store.create(make_profile("a")).unwrap();
        store.set_active("a").unwrap();
        let active = store.active().unwrap();
        assert_eq!(active.name, "a");
    }

    #[test]
    fn test_list_sorted() {
        let mut store = ProfileStore::new();
        store.create(make_profile("c")).unwrap();
        store.create(make_profile("a")).unwrap();
        store.create(make_profile("b")).unwrap();

        let names: Vec<&str> = store.names();
        assert_eq!(names, vec!["a", "b", "c"]);
    }

    #[test]
    fn test_names() {
        let mut store = ProfileStore::new();
        store.create(make_profile("x")).unwrap();
        store.create(make_profile("y")).unwrap();
        let names = store.names();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"x"));
        assert!(names.contains(&"y"));
    }

    #[test]
    fn test_save_and_load() {
        let dir = setup();
        let path = dir.join("profiles.toml");

        let mut store = ProfileStore::new();
        store.create(make_profile("fast")).unwrap();
        store.create(make_profile("slow")).unwrap();
        store.set_active("fast").unwrap();
        store.save(&path).unwrap();

        let loaded = ProfileStore::load(&path).unwrap();
        assert_eq!(loaded.count(), 2);
        assert_eq!(loaded.active_name(), Some("fast"));
        assert_eq!(loaded.get("slow").unwrap().server.port, 8080);

        teardown(&dir);
    }

    #[test]
    fn test_load_nonexistent() {
        let dir = setup();
        let store = ProfileStore::load(&dir.join("nope.toml")).unwrap();
        assert!(store.is_empty());
        teardown(&dir);
    }

    #[test]
    fn test_to_user_config() {
        let mut profile = make_profile("test");
        profile.server.port = 5000;
        profile.inference.n_gpu_layers = 35;

        let config = profile.to_user_config();
        assert_eq!(config.server.port, 5000);
        assert_eq!(config.inference.n_gpu_layers, 35);
    }

    #[test]
    fn test_from_user_config() {
        let mut config = UserConfig::default();
        config.server.port = 7777;
        let profile = ModelProfile::from_user_config("my_profile", &config);
        assert_eq!(profile.name, "my_profile");
        assert_eq!(profile.server.port, 7777);
    }
}
