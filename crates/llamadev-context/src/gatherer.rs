use anyhow::Result;
use llamadev_common::traits::FileContext;
use llamadev_common::types::{FileContent, FilePath, TokenCount};
use llamadev_workspace::Workspace;

use crate::budget::{ContextBudget, FileWithSize, apply_budget};
use crate::selector::{FileSelector, SelectorConfig};
use crate::sort::{FileEntry, sort_files};
use crate::workspace_index::WorkspaceIndex;

#[derive(Debug, Clone, Default)]
pub struct GatherConfig {
    pub selector: SelectorConfig,
    pub budget: ContextBudget,
    pub index: Option<WorkspaceIndex>,
}

#[derive(Debug, Clone)]
pub struct GatheredContext {
    pub files: Vec<FileContext>,
    pub total_files_in_workspace: usize,
    pub filtered_files: usize,
    pub budgeted_files: usize,
    pub loaded_files: usize,
    pub total_tokens: usize,
    pub index: Option<WorkspaceIndex>,
}

pub struct ContextGatherer;

impl ContextGatherer {
    pub fn gather(workspace: &Workspace, config: &GatherConfig) -> Result<GatheredContext> {
        let root = workspace.root().to_path_buf();

        let (all_file_paths, total_files_in_workspace) = match &config.index {
            Some(index) => {
                let paths: Vec<String> = index.files().iter().map(|f| f.path.clone()).collect();
                (paths, index.file_count())
            }
            None => {
                let abs_paths = workspace.list_files()?;
                let total = abs_paths.len();
                let rel: Vec<String> = abs_paths
                    .iter()
                    .filter_map(|p| match p.strip_prefix(&root) {
                        Ok(rel) => Some(rel.to_string_lossy().to_string()),
                        Err(_) => {
                            tracing::warn!("Skipping file outside workspace root: {}", p.display());
                            None
                        }
                    })
                    .collect();
                (rel, total)
            }
        };

        let selector = FileSelector::new(config.selector.clone());
        let filtered = selector.select(all_file_paths);
        let filtered_files = filtered.len();

        let mut entries: Vec<FileEntry> = filtered
            .iter()
            .map(|p| {
                let indexed = config
                    .index
                    .as_ref()
                    .and_then(|index| index.files().iter().find(|f| f.path == *p))
                    .map(|entry| (entry.size_bytes, entry.modified));
                let (size, modified) =
                    indexed.unwrap_or_else(|| match std::fs::metadata(root.join(p)) {
                        Ok(m) => (
                            m.len(),
                            m.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                        ),
                        Err(_) => (0, std::time::SystemTime::UNIX_EPOCH),
                    });
                FileEntry {
                    path: p.clone(),
                    size_bytes: size,
                    modified,
                }
            })
            .collect();
        // Enforce max_file_size_bytes from selector config
        entries.retain(|e| e.size_bytes <= config.selector.max_file_size_bytes);
        entries = sort_files(entries);

        let files_with_sizes: Vec<FileWithSize> = entries
            .into_iter()
            .map(|e| FileWithSize::new(e.path, e.size_bytes))
            .collect();
        let budgeted = apply_budget(files_with_sizes, &config.budget);
        let budgeted_files = budgeted.len();

        let mut files = Vec::new();
        let mut total_tokens = 0usize;

        for f in &budgeted {
            match workspace.read_file(&f.path) {
                Ok(content) => {
                    let token_count = content.len() / 4;
                    total_tokens += token_count;
                    files.push(FileContext {
                        path: FilePath::new(&f.path),
                        content: FileContent::new(content),
                        relevance_score: 1.0,
                        token_count: TokenCount::new(token_count),
                    });
                }
                Err(e) => {
                    tracing::warn!("Failed to read '{}': {}", f.path, e);
                }
            }
        }

        let loaded_files = files.len();

        Ok(GatheredContext {
            files,
            total_files_in_workspace,
            filtered_files,
            budgeted_files,
            loaded_files,
            total_tokens,
            index: config.index.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn create_test_workspace() -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("llamadev_gatherer_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("src/main.rs"),
            "fn main() {\n    println!(\"hello\");\n}",
        )
        .unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        )
        .unwrap();
        fs::write(dir.join("README.md"), "# Test Project").unwrap();
        fs::write(dir.join("config.toml"), "[package]\nname = \"test\"").unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/config"), "git config").unwrap();
        dir
    }

    #[test]
    fn test_gather_basic() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = GatherConfig::default();

        let result = ContextGatherer::gather(&workspace, &config).unwrap();

        assert!(result.total_files_in_workspace >= 4);
        assert!(result.loaded_files >= 3);
        assert!(result.total_tokens > 0);
        assert!(!result.files.is_empty());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_filters_git() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = GatherConfig::default();

        let result = ContextGatherer::gather(&workspace, &config).unwrap();

        for file in &result.files {
            let path_str = file.path.to_string();
            assert!(!path_str.contains(".git/"), "Should not include .git files");
        }

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_respects_budget() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = GatherConfig {
            budget: ContextBudget {
                max_files: 2,
                max_total_bytes: 1000,
            },
            ..Default::default()
        };

        let result = ContextGatherer::gather(&workspace, &config).unwrap();

        assert!(result.loaded_files <= 2);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_empty_workspace() {
        let dir =
            std::env::temp_dir().join(format!("llamadev_gatherer_empty_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let workspace = Workspace::open(&dir).unwrap();
        let config = GatherConfig::default();

        let result = ContextGatherer::gather(&workspace, &config).unwrap();

        assert_eq!(result.total_files_in_workspace, 0);
        assert_eq!(result.loaded_files, 0);
        assert_eq!(result.total_tokens, 0);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_file_paths_are_relative() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = GatherConfig::default();

        let result = ContextGatherer::gather(&workspace, &config).unwrap();

        for file in &result.files {
            assert!(file.path.is_relative(), "File paths should be relative");
        }

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_content_not_empty() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let config = GatherConfig::default();

        let result = ContextGatherer::gather(&workspace, &config).unwrap();

        assert!(!result.files.is_empty());
        for file in &result.files {
            assert!(!file.content.is_empty(), "File content should not be empty");
        }

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_with_index() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();
        let config = GatherConfig {
            index: Some(index),
            ..Default::default()
        };

        let result = ContextGatherer::gather(&workspace, &config).unwrap();

        assert!(
            result.index.is_some(),
            "GatheredContext should contain the index"
        );
        assert!(result.loaded_files >= 3, "Should load files from workspace");
        assert!(result.total_tokens > 0);

        let idx = result.index.as_ref().unwrap();
        assert!(
            idx.file_count() >= 4,
            "Index should have >= 4 files, got {}",
            idx.file_count()
        );
        assert!(idx.languages().contains_key("Rust"));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_with_index_matches_without_index() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();

        let config_without = GatherConfig::default();
        let result_without = ContextGatherer::gather(&workspace, &config_without).unwrap();

        let index = WorkspaceIndex::build(&workspace).unwrap();
        let config_with = GatherConfig {
            index: Some(index),
            ..Default::default()
        };
        let result_with = ContextGatherer::gather(&workspace, &config_with).unwrap();

        assert_eq!(
            result_without.loaded_files, result_with.loaded_files,
            "Loaded files should match with/without index"
        );
        assert_eq!(
            result_without.total_tokens, result_with.total_tokens,
            "Total tokens should match with/without index"
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_gather_index_language_info_available() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();
        let config = GatherConfig {
            index: Some(index),
            ..Default::default()
        };

        let result = ContextGatherer::gather(&workspace, &config).unwrap();
        let idx = result.index.as_ref().unwrap();

        let rust_files = idx.files_by_language("Rust");
        assert!(!rust_files.is_empty(), "Should have Rust files indexed");

        for f in &rust_files {
            assert_eq!(f.language, "Rust");
            assert_eq!(f.extension, "rs");
        }

        fs::remove_dir_all(&dir).unwrap();
    }
}
