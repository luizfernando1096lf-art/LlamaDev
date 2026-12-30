use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImpactLevel {
    None,
    Low,
    Medium,
    High,
}

impl std::fmt::Display for ImpactLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImpactLevel::None => write!(f, "None"),
            ImpactLevel::Low => write!(f, "Low"),
            ImpactLevel::Medium => write!(f, "Medium"),
            ImpactLevel::High => write!(f, "High"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArgDescription {
    pub name: String,
    pub description: String,
    pub when_use: String,
    pub when_avoid: String,
    pub impact_cpu: ImpactLevel,
    pub impact_gpu: ImpactLevel,
    pub impact_ram: ImpactLevel,
    pub impact_vram: ImpactLevel,
    pub impact_speed: ImpactLevel,
    pub impact_quality: ImpactLevel,
}

pub struct ArgDescriptionCatalog {
    descriptions: HashMap<String, ArgDescription>,
}

impl ArgDescriptionCatalog {
    pub fn load(data_dir: &Path) -> Result<Self, anyhow::Error> {
        let mut descriptions = HashMap::new();

        let categories = [
            "common",
            "sampling",
            "server",
            "multimodal",
            "speculative",
            "draft",
            "logging",
        ];

        for category in &categories {
            let file_path = data_dir.join(format!("arg_{}.json", category));
            if file_path.exists() {
                let content = fs::read_to_string(&file_path)?;
                let entries: Vec<ArgDescription> = serde_json::from_str(&content)?;
                for entry in entries {
                    descriptions.insert(entry.name.clone(), entry);
                }
            }
        }

        Ok(Self { descriptions })
    }

    pub fn get(&self, arg_name: &str) -> Option<&ArgDescription> {
        self.descriptions.get(arg_name)
    }

    pub fn all(&self) -> Vec<&ArgDescription> {
        self.descriptions.values().collect()
    }

    pub fn count(&self) -> usize {
        self.descriptions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
    }

    #[test]
    fn test_load_catalog() {
        let catalog = ArgDescriptionCatalog::load(&test_data_dir());
        assert!(catalog.is_ok());
        let catalog = catalog.unwrap();
        assert!(catalog.count() > 100);
    }

    #[test]
    fn test_get_description() {
        let catalog = ArgDescriptionCatalog::load(&test_data_dir()).unwrap();
        let desc = catalog.get("--threads");
        assert!(desc.is_some());
        let desc = desc.unwrap();
        assert!(!desc.description.is_empty());
        assert!(!desc.when_use.is_empty());
        assert!(!desc.when_avoid.is_empty());
    }

    #[test]
    fn test_all_returns_descriptions() {
        let catalog = ArgDescriptionCatalog::load(&test_data_dir()).unwrap();
        let all = catalog.all();
        assert!(all.len() > 100);
    }

    #[test]
    fn test_get_nonexistent_returns_none() {
        let catalog = ArgDescriptionCatalog::load(&test_data_dir()).unwrap();
        assert!(catalog.get("--nonexistent").is_none());
    }

    #[test]
    fn test_all_categories_loaded() {
        let catalog = ArgDescriptionCatalog::load(&test_data_dir()).unwrap();
        assert!(catalog.get("--threads").is_some());
        assert!(catalog.get("--temp").is_some());
        assert!(catalog.get("--port").is_some());
        assert!(catalog.get("--mmproj").is_some());
        assert!(catalog.get("--spec-type").is_some());
        assert!(catalog.get("--model-draft").is_some());
        assert!(catalog.get("--verbose").is_some());
    }

    #[test]
    fn test_impact_levels() {
        let catalog = ArgDescriptionCatalog::load(&test_data_dir()).unwrap();
        let desc = catalog.get("--n-gpu-layers").unwrap();
        assert!(desc.impact_gpu == ImpactLevel::High);
        assert!(desc.impact_vram == ImpactLevel::High);
    }
}
