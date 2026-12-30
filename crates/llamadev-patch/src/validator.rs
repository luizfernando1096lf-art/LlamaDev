use super::parser::{ParsedPatch, PatchOperation};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub file_path: String,
    pub valid: bool,
    pub errors: Vec<String>,
}

pub struct PatchValidator;

impl PatchValidator {
    pub fn validate(patches: &[ParsedPatch], base_dir: Option<&str>) -> Vec<ValidationResult> {
        Self::validate_with_workspace(patches, base_dir, None)
    }

    pub fn validate_with_workspace(
        patches: &[ParsedPatch],
        base_dir: Option<&str>,
        workspace_root: Option<&Path>,
    ) -> Vec<ValidationResult> {
        patches
            .iter()
            .map(|p| Self::validate_single(p, base_dir, workspace_root))
            .collect()
    }

    fn validate_single(
        patch: &ParsedPatch,
        base_dir: Option<&str>,
        workspace_root: Option<&Path>,
    ) -> ValidationResult {
        let mut errors = Vec::new();

        if patch.file_path.is_empty() {
            errors.push("File path is empty".to_string());
            return ValidationResult {
                file_path: patch.file_path.clone(),
                valid: false,
                errors,
            };
        }

        let rel = Path::new(&patch.file_path);
        let full_path = match base_dir {
            Some(dir) => Path::new(dir).join(rel),
            None => match workspace_root {
                Some(root) if rel.is_relative() => root.join(rel),
                _ => rel.to_path_buf(),
            },
        };

        if let Some(root) = workspace_root
            && let Err(e) = Self::check_workspace_boundary(&full_path, root)
        {
            errors.push(e);
        }

        match patch.operation {
            PatchOperation::Create => {
                if full_path.exists() {
                    errors.push(format!("File already exists: {}", patch.file_path));
                }
                if patch.content.trim().is_empty() {
                    errors.push("Content is empty for create operation".to_string());
                }
            }
            PatchOperation::Modify => {
                if !full_path.exists() {
                    errors.push(format!("File not found: {}", patch.file_path));
                } else if !full_path.is_file() {
                    errors.push(format!("Path is not a file: {}", patch.file_path));
                } else if std::fs::metadata(&full_path)
                    .map(|m| m.len() > 10 * 1024 * 1024)
                    .unwrap_or(true)
                {
                    errors.push(format!("File too large (>10 MiB): {}", patch.file_path));
                } else {
                    match std::fs::read_to_string(&full_path) {
                        Ok(content) => {
                            for hunk in &patch.hunks {
                                let lines: Vec<&str> = content.lines().collect();
                                let base = hunk.old_start.saturating_sub(1);
                                for (i, removed) in hunk.removed.iter().enumerate() {
                                    let offset = hunk.removed_offsets.get(i).copied().unwrap_or(i);
                                    let line_idx = base + offset;
                                    if line_idx >= lines.len() {
                                        errors.push(format!(
                                            "Line {} out of range in {} (file has {} lines)",
                                            line_idx + 1,
                                            patch.file_path,
                                            lines.len()
                                        ));
                                    } else if lines[line_idx] != removed {
                                        errors.push(format!(
                                            "Content mismatch at line {}: expected '{}', found '{}'",
                                            line_idx + 1,
                                            removed,
                                            lines[line_idx]
                                        ));
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            errors.push(format!("Cannot read file '{}': {}", patch.file_path, e))
                        }
                    }
                }
            }
        }

        ValidationResult {
            file_path: patch.file_path.clone(),
            valid: errors.is_empty(),
            errors,
        }
    }

    pub fn all_valid(results: &[ValidationResult]) -> bool {
        results.iter().all(|r| r.valid)
    }

    pub fn errors(results: &[ValidationResult]) -> Vec<&ValidationResult> {
        results.iter().filter(|r| !r.valid).collect()
    }

    fn ensure_no_symlink(path: &Path) -> Result<(), String> {
        let mut current = std::path::PathBuf::new();
        for comp in path.components() {
            current.push(comp.as_os_str());
            if current.exists() {
                let meta = std::fs::symlink_metadata(&current)
                    .map_err(|e| format!("Cannot stat '{}': {}", current.display(), e))?;
                if meta.file_type().is_symlink() {
                    return Err(format!(
                        "Path '{}' contains symlink '{}' and is rejected",
                        path.display(),
                        current.display()
                    ));
                }
            }
        }
        Ok(())
    }

    fn split_existing_prefix(path: &Path) -> (Option<std::path::PathBuf>, std::path::PathBuf) {
        let mut ancestor = path.to_path_buf();
        let mut suffix = std::path::PathBuf::new();
        loop {
            if ancestor.exists() {
                return (Some(ancestor), suffix);
            }
            if let Some(parent) = ancestor.parent() {
                if parent.as_os_str().is_empty() || parent == ancestor {
                    return (None, path.to_path_buf());
                }
                if let Some(name) = ancestor.file_name() {
                    suffix = Path::new(name).join(&suffix);
                }
                ancestor = parent.to_path_buf();
            } else {
                return (None, path.to_path_buf());
            }
        }
    }

    fn check_workspace_boundary(path: &Path, workspace_root: &Path) -> Result<(), String> {
        if path.as_os_str().is_empty() {
            return Err("Path is empty".to_string());
        }
        for component in path.components() {
            match component {
                std::path::Component::ParentDir => {
                    return Err(format!(
                        "Path '{}' contains '..' traversal and is rejected",
                        path.display()
                    ));
                }
                std::path::Component::CurDir if path.as_os_str() != "." => {
                    return Err(format!(
                        "Path '{}' contains '.' component and is rejected",
                        path.display()
                    ));
                }
                _ => {}
            }
        }

        let canonical_root = workspace_root.canonicalize().map_err(|e| {
            format!(
                "Cannot resolve workspace root '{}': {}",
                workspace_root.display(),
                e
            )
        })?;

        if path.is_relative() {
            let full = canonical_root.join(path);
            let (ancestor, suffix) = Self::split_existing_prefix(&full);
            if let Some(anc) = ancestor {
                let canon_anc = anc
                    .canonicalize()
                    .map_err(|e| format!("Cannot resolve ancestor '{}': {}", anc.display(), e))?;
                if !canon_anc.starts_with(&canonical_root) {
                    return Err(format!(
                        "Path '{}' resolves outside workspace root '{}'",
                        path.display(),
                        workspace_root.display()
                    ));
                }
                let reconstructed = if suffix.as_os_str().is_empty() {
                    canon_anc
                } else {
                    canon_anc.join(suffix)
                };
                if !reconstructed.starts_with(&canonical_root) {
                    return Err(format!(
                        "Path '{}' resolves outside workspace root '{}'",
                        path.display(),
                        workspace_root.display()
                    ));
                }
                Self::ensure_no_symlink(&full)?;
                return Ok(());
            }
            if full.starts_with(&canonical_root) {
                return Ok(());
            }
            return Err(format!(
                "Path '{}' resolves outside workspace root '{}'",
                path.display(),
                workspace_root.display()
            ));
        }

        let (ancestor, suffix) = Self::split_existing_prefix(path);
        let canonical = if let Some(anc) = ancestor {
            let canon_anc = anc
                .canonicalize()
                .map_err(|e| format!("Cannot resolve path '{}': {}", path.display(), e))?;
            if suffix.as_os_str().is_empty() {
                canon_anc
            } else {
                let fname = path
                    .file_name()
                    .ok_or_else(|| format!("Path '{}' has no file name", path.display()))?;
                if fname.is_empty() {
                    return Err(format!("Path '{}' has empty file name", path.display()));
                }
                canon_anc.join(suffix)
            }
        } else if let Some(parent) = path.parent() {
            let canon_parent = parent
                .canonicalize()
                .map_err(|e| format!("Cannot resolve path '{}': {}", path.display(), e))?;
            let fname = path
                .file_name()
                .ok_or_else(|| format!("Path '{}' has no file name", path.display()))?;
            canon_parent.join(fname)
        } else {
            return Err(format!(
                "Cannot resolve path '{}': no parent",
                path.display()
            ));
        };

        if !canonical.starts_with(&canonical_root) {
            return Err(format!(
                "Path '{}' is outside workspace root '{}'",
                path.display(),
                workspace_root.display()
            ));
        }

        if path.exists() {
            Self::ensure_no_symlink(path)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::parser::{Hunk, ParsedPatch, PatchOperation};
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn setup() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("llamadev_validator_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn teardown(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_validate_empty_path() {
        let patch = ParsedPatch {
            file_path: String::new(),
            operation: PatchOperation::Create,
            content: "test".to_string(),
            language: None,
            hunks: vec![],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(!results[0].valid);
        assert!(results[0].errors[0].contains("empty"));
    }

    #[test]
    fn test_validate_create_file_exists() {
        let dir = setup();
        let file = dir.join("exists.txt");
        fs::write(&file, "content").unwrap();

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Create,
            content: "new".to_string(),
            language: None,
            hunks: vec![],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(!results[0].valid);
        assert!(results[0].errors[0].contains("already exists"));

        teardown(&dir);
    }

    #[test]
    fn test_validate_create_empty_content() {
        let dir = setup();
        let file = dir.join("empty.txt");

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Create,
            content: "   ".to_string(),
            language: None,
            hunks: vec![],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(!results[0].valid);
        assert!(results[0].errors[0].contains("empty"));

        teardown(&dir);
    }

    #[test]
    fn test_validate_modify_file_not_found() {
        let patch = ParsedPatch {
            file_path: "no_such_file.txt".to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["old".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(!results[0].valid);
        assert!(results[0].errors[0].contains("not found"));
    }

    #[test]
    fn test_validate_modify_content_mismatch() {
        let dir = setup();
        let file = dir.join("mismatch.txt");
        fs::write(&file, "actual\nline2").unwrap();

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["expected".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(!results[0].valid);
        assert!(results[0].errors[0].contains("mismatch"));

        teardown(&dir);
    }

    #[test]
    fn test_validate_modify_valid() {
        let dir = setup();
        let file = dir.join("valid.txt");
        fs::write(&file, "line1\nline2").unwrap();

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["line1".to_string()],
                added: vec!["LINE1".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(results[0].valid);
        assert!(results[0].errors.is_empty());

        teardown(&dir);
    }

    #[test]
    fn test_validate_create_valid() {
        let dir = setup();
        let file = dir.join("new.txt");

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Create,
            content: "hello world".to_string(),
            language: None,
            hunks: vec![],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(results[0].valid);

        teardown(&dir);
    }

    #[test]
    fn test_all_valid() {
        let results = vec![
            ValidationResult {
                file_path: "a".into(),
                valid: true,
                errors: vec![],
            },
            ValidationResult {
                file_path: "b".into(),
                valid: true,
                errors: vec![],
            },
        ];
        assert!(PatchValidator::all_valid(&results));
    }

    #[test]
    fn test_all_valid_with_error() {
        let results = vec![
            ValidationResult {
                file_path: "a".into(),
                valid: true,
                errors: vec![],
            },
            ValidationResult {
                file_path: "b".into(),
                valid: false,
                errors: vec!["err".into()],
            },
        ];
        assert!(!PatchValidator::all_valid(&results));
    }

    #[test]
    fn test_with_base_dir() {
        let dir = setup();
        let file = dir.join("based.txt");
        fs::write(&file, "content").unwrap();

        let patch = ParsedPatch {
            file_path: "based.txt".to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["content".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = PatchValidator::validate(&[patch], Some(dir.to_str().unwrap()));
        assert!(results[0].valid);

        teardown(&dir);
    }

    #[test]
    fn test_validate_rejects_outside_workspace() {
        let dir = setup();
        let outside = std::env::temp_dir().join(format!(
            "llamadev_validator_outside_{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&outside).unwrap();
        let file = outside.join("evil.txt");
        fs::write(&file, "content").unwrap();

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["content".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = PatchValidator::validate_with_workspace(&[patch], None, Some(dir.as_path()));
        assert!(!results[0].valid);
        assert!(
            results[0]
                .errors
                .iter()
                .any(|e| e.contains("outside workspace"))
        );

        teardown(&dir);
        teardown(&outside);
    }

    #[test]
    fn test_validate_accepts_within_workspace() {
        let dir = setup();
        let file = dir.join("good.txt");
        fs::write(&file, "content").unwrap();

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["content".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = PatchValidator::validate_with_workspace(&[patch], None, Some(dir.as_path()));
        assert!(results[0].valid);

        teardown(&dir);
    }

    #[test]
    fn test_validate_relative_path_uses_workspace_root() {
        let dir = setup();
        let file = dir.join("inside.txt");
        fs::write(&file, "content").unwrap();

        let patch = ParsedPatch {
            file_path: "inside.txt".to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["content".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = PatchValidator::validate_with_workspace(&[patch], None, Some(dir.as_path()));
        assert!(results[0].valid, "{:?}", results[0].errors);

        teardown(&dir);
    }

    #[test]
    fn test_validate_modify_non_utf8_file_is_invalid() {
        let dir = setup();
        let file = dir.join("binary.bin");
        fs::write(&file, [0xFF, 0xFE, 0x00]).unwrap();

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![],
        };
        let results = PatchValidator::validate(&[patch], None);
        assert!(!results[0].valid);

        teardown(&dir);
    }

    #[test]
    fn test_validate_rejects_traversal() {
        let dir = setup();

        let patch = ParsedPatch {
            file_path: "../../../etc/passwd".to_string(),
            operation: PatchOperation::Create,
            content: "evil".to_string(),
            language: None,
            hunks: vec![],
        };
        let results = PatchValidator::validate_with_workspace(&[patch], None, Some(dir.as_path()));
        assert!(!results[0].valid);
        assert!(results[0].errors.iter().any(|e| e.contains("traversal")));

        teardown(&dir);
    }
}
