use super::parser::{Hunk, ParsedPatch, PatchOperation};
use llamadev_permission::{PermissionProvider, PermissionRequest, RiskLevel, SensitiveAction};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ApplyResult {
    pub file_path: String,
    pub operation: PatchOperation,
    pub success: bool,
    pub error: Option<String>,
}

pub struct PatchApplicator {
    backup_dir: PathBuf,
    workspace_root: Option<PathBuf>,
    permission_provider: Option<Box<dyn PermissionProvider>>,
}

impl PatchApplicator {
    pub fn new(backup_dir: impl Into<PathBuf>) -> Self {
        let backup_dir = backup_dir.into();
        fs::create_dir_all(&backup_dir).ok();
        Self {
            backup_dir,
            workspace_root: None,
            permission_provider: None,
        }
    }

    pub fn with_workspace_root(
        backup_dir: impl Into<PathBuf>,
        workspace_root: impl Into<PathBuf>,
    ) -> Self {
        let backup_dir = backup_dir.into();
        fs::create_dir_all(&backup_dir).ok();
        Self {
            backup_dir,
            workspace_root: Some(workspace_root.into()),
            permission_provider: None,
        }
    }

    pub fn with_permission_provider(
        backup_dir: impl Into<PathBuf>,
        workspace_root: Option<PathBuf>,
        provider: Box<dyn PermissionProvider>,
    ) -> Self {
        let backup_dir = backup_dir.into();
        fs::create_dir_all(&backup_dir).ok();
        Self {
            backup_dir,
            workspace_root,
            permission_provider: Some(provider),
        }
    }

    fn request_file_permission(&self, patch: &ParsedPatch) -> Result<(), String> {
        let Some(ref provider) = self.permission_provider else {
            return Ok(());
        };

        let action = match patch.operation {
            PatchOperation::Create => SensitiveAction::ModifySystemFiles,
            PatchOperation::Modify => SensitiveAction::ModifySystemFiles,
        };

        let description = match patch.operation {
            PatchOperation::Create => format!("Create file: {}", patch.file_path),
            PatchOperation::Modify => format!("Modify file: {}", patch.file_path),
        };

        let request = PermissionRequest::new(
            action,
            &description,
            "Patch application requested by agent",
            "File will be created or modified on disk",
            RiskLevel::Medium,
        )
        .with_path(&patch.file_path);

        let decision = provider.request_permission(&request);
        match decision {
            llamadev_permission::PermissionDecision::Cancel => {
                Err("Permission denied by user".to_string())
            }
            _ => Ok(()),
        }
    }

    fn ensure_no_symlink(&self, path: &Path) -> Result<(), String> {
        let mut current = PathBuf::new();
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

    fn split_existing_prefix(path: &Path) -> (Option<PathBuf>, PathBuf) {
        let mut ancestor = path.to_path_buf();
        let mut suffix = PathBuf::new();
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

    fn validate_within_workspace(&self, file_path: &str) -> Result<(), String> {
        let Some(ref root) = self.workspace_root else {
            return Ok(());
        };

        let path = Path::new(file_path);

        if file_path.is_empty() {
            return Err("Path is empty".to_string());
        }

        for component in path.components() {
            match component {
                std::path::Component::ParentDir => {
                    return Err(format!(
                        "Path '{}' contains '..' traversal and is rejected",
                        file_path
                    ));
                }
                std::path::Component::CurDir if file_path != "." => {
                    return Err(format!(
                        "Path '{}' contains '.' component and is rejected",
                        file_path
                    ));
                }
                _ => {}
            }
        }

        let canonical_root = root
            .canonicalize()
            .map_err(|e| format!("Cannot resolve workspace root '{}': {}", root.display(), e))?;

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
                        file_path,
                        root.display()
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
                        file_path,
                        root.display()
                    ));
                }
                self.ensure_no_symlink(&full)?;
                return Ok(());
            }
            if full.starts_with(&canonical_root) {
                return Ok(());
            }
            return Err(format!(
                "Path '{}' resolves outside workspace root '{}'",
                file_path,
                root.display()
            ));
        }

        // Absolute
        let (ancestor, suffix) = Self::split_existing_prefix(path);
        let canonical = if let Some(anc) = ancestor {
            let canon_anc = anc
                .canonicalize()
                .map_err(|e| format!("Cannot resolve path '{}': {}", file_path, e))?;
            if suffix.as_os_str().is_empty() {
                canon_anc
            } else {
                let fname = path
                    .file_name()
                    .ok_or_else(|| format!("Path '{}' has no file name", file_path))?;
                if fname.is_empty() {
                    return Err(format!("Path '{}' has empty file name", file_path));
                }
                canon_anc.join(suffix)
            }
        } else if let Some(parent) = path.parent() {
            let canon_parent = parent
                .canonicalize()
                .map_err(|e| format!("Cannot resolve path '{}': {}", file_path, e))?;
            let fname = path
                .file_name()
                .ok_or_else(|| format!("Path '{}' has no file name", file_path))?;
            canon_parent.join(fname)
        } else {
            return Err(format!("Cannot resolve path '{}': no parent", file_path));
        };

        if !canonical.starts_with(&canonical_root) {
            return Err(format!(
                "Path '{}' is outside workspace root '{}'",
                file_path,
                root.display()
            ));
        }

        if path.exists() {
            self.ensure_no_symlink(path)?;
        }

        Ok(())
    }

    /// Resolve a patch path against the workspace root when it is relative.
    /// Without this, relative paths would be validated against the workspace
    /// but actually read/written relative to the process working directory.
    fn resolve_path(&self, file_path: &str) -> PathBuf {
        let path = Path::new(file_path);
        match &self.workspace_root {
            Some(root) if path.is_relative() => root.join(path),
            _ => path.to_path_buf(),
        }
    }

    pub fn apply(&self, patches: &[ParsedPatch]) -> Vec<ApplyResult> {
        let mut results = Vec::new();
        for patch in patches {
            results.push(self.apply_single(patch));
        }
        results
    }

    fn apply_single(&self, patch: &ParsedPatch) -> ApplyResult {
        match patch.operation {
            PatchOperation::Create => self.apply_create(patch),
            PatchOperation::Modify => self.apply_modify(patch),
        }
    }

    fn apply_create(&self, patch: &ParsedPatch) -> ApplyResult {
        if patch.file_path.is_empty() {
            return ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Create,
                success: false,
                error: Some("No file path specified".to_string()),
            };
        }

        let resolved = self.resolve_path(&patch.file_path);
        let path = resolved.as_path();

        if let Err(e) = self.validate_within_workspace(&patch.file_path) {
            return ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Create,
                success: false,
                error: Some(e),
            };
        }

        if let Err(e) = self.request_file_permission(patch) {
            return ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Create,
                success: false,
                error: Some(e),
            };
        }

        if let Some(parent) = path.parent() {
            // Ensure parent has no symlink before creating
            if let Err(e) = self.ensure_no_symlink(parent) {
                return ApplyResult {
                    file_path: patch.file_path.clone(),
                    operation: PatchOperation::Create,
                    success: false,
                    error: Some(e),
                };
            }
            if let Err(e) = fs::create_dir_all(parent) {
                return ApplyResult {
                    file_path: patch.file_path.clone(),
                    operation: PatchOperation::Create,
                    success: false,
                    error: Some(format!("Failed to create directory: {}", e)),
                };
            }
        }

        // Atomic create_new to avoid TOCTOU overwrite race
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(mut file) => {
                use std::io::Write;
                if let Err(e) = file.write_all(patch.content.as_bytes()) {
                    let _ = fs::remove_file(path);
                    return ApplyResult {
                        file_path: patch.file_path.clone(),
                        operation: PatchOperation::Create,
                        success: false,
                        error: Some(format!("Failed to write: {}", e)),
                    };
                }
                let _ = file.sync_all();
                ApplyResult {
                    file_path: patch.file_path.clone(),
                    operation: PatchOperation::Create,
                    success: true,
                    error: None,
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Create,
                success: false,
                error: Some(format!("File already exists: {}", patch.file_path)),
            },
            Err(e) => ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Create,
                success: false,
                error: Some(format!("Failed to create: {}", e)),
            },
        }
    }

    fn apply_modify(&self, patch: &ParsedPatch) -> ApplyResult {
        if let Err(e) = self.validate_within_workspace(&patch.file_path) {
            return ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Modify,
                success: false,
                error: Some(e),
            };
        }

        if let Err(e) = self.request_file_permission(patch) {
            return ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Modify,
                success: false,
                error: Some(e),
            };
        }

        let resolved = self.resolve_path(&patch.file_path);
        let path = resolved.as_path();
        if !path.exists() {
            return ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Modify,
                success: false,
                error: Some(format!("File not found: {}", patch.file_path)),
            };
        }

        let original = match (|| -> Result<String, String> {
            let meta = std::fs::metadata(path).map_err(|e| format!("Failed to stat: {}", e))?;
            if meta.len() > 10 * 1024 * 1024 {
                return Err(format!("File too large ({} bytes)", meta.len()));
            }
            std::fs::read_to_string(path).map_err(|e| format!("Failed to read: {}", e))
        })() {
            Ok(c) => c,
            Err(e) => {
                return ApplyResult {
                    file_path: patch.file_path.clone(),
                    operation: PatchOperation::Modify,
                    success: false,
                    error: Some(e),
                };
            }
        };

        let backup_path = self.backup_path(&patch.file_path);
        if let Err(e) = fs::write(&backup_path, &original) {
            return ApplyResult {
                file_path: patch.file_path.clone(),
                operation: PatchOperation::Modify,
                success: false,
                error: Some(format!("Failed to backup: {}", e)),
            };
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&backup_path, std::fs::Permissions::from_mode(0o600));
        }

        match self.apply_hunks(&original, &patch.hunks) {
            Ok(new_content) => {
                // Atomic write via temp file
                let tmp_path = {
                    let rnd: u64 = {
                        use std::collections::hash_map::DefaultHasher;
                        use std::hash::{Hash, Hasher};
                        let mut h = DefaultHasher::new();
                        format!("{:?}{}", std::time::SystemTime::now(), new_content.len())
                            .hash(&mut h);
                        h.finish()
                    };
                    path.with_file_name(format!(".tmp.{:016x}", rnd))
                };
                // Refuse if tmp path is a symlink (hijack guard)
                if std::fs::symlink_metadata(&tmp_path)
                    .map(|m| m.file_type().is_symlink())
                    .unwrap_or(false)
                {
                    return ApplyResult {
                        file_path: patch.file_path.clone(),
                        operation: PatchOperation::Modify,
                        success: false,
                        error: Some("Temp path is a symlink, refusing".to_string()),
                    };
                }
                let write_res = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&tmp_path)
                    .and_then(|mut f| {
                        use std::io::Write;
                        f.write_all(new_content.as_bytes())
                            .and_then(|_| f.sync_all())
                    });
                if let Err(e) = write_res {
                    let _ = fs::remove_file(&tmp_path);
                    let _ = fs::write(path, &original);
                    return ApplyResult {
                        file_path: patch.file_path.clone(),
                        operation: PatchOperation::Modify,
                        success: false,
                        error: Some(format!("Failed to write temp: {}", e)),
                    };
                }
                if let Err(e) = fs::rename(&tmp_path, path) {
                    let _ = fs::remove_file(&tmp_path);
                    let _ = fs::write(path, &original);
                    return ApplyResult {
                        file_path: patch.file_path.clone(),
                        operation: PatchOperation::Modify,
                        success: false,
                        error: Some(format!("Failed to rename: {}", e)),
                    };
                }
                let _ = fs::remove_file(&backup_path);
                ApplyResult {
                    file_path: patch.file_path.clone(),
                    operation: PatchOperation::Modify,
                    success: true,
                    error: None,
                }
            }
            Err(e) => {
                let _ = fs::remove_file(&backup_path);
                ApplyResult {
                    file_path: patch.file_path.clone(),
                    operation: PatchOperation::Modify,
                    success: false,
                    error: Some(format!("Failed to apply: {}", e)),
                }
            }
        }
    }

    fn apply_hunks(&self, original: &str, hunks: &[Hunk]) -> Result<String, String> {
        let mut lines: Vec<String> = original.lines().map(|l| l.to_string()).collect();
        for hunk in hunks {
            self.apply_hunk(&mut lines, hunk)?;
        }
        Ok(lines.join("\n"))
    }

    fn apply_hunk(&self, lines: &mut Vec<String>, hunk: &Hunk) -> Result<(), String> {
        if hunk.old_start == 0 {
            return Err("Invalid hunk: old_start must be >= 1".to_string());
        }
        let base = hunk.old_start - 1;

        for (i, content) in hunk.removed.iter().enumerate() {
            let offset = hunk.removed_offsets.get(i).copied().unwrap_or(i);
            let line_idx = base + offset;
            if line_idx >= lines.len() {
                return Err(format!(
                    "Line {} out of range (file has {} lines)",
                    line_idx + 1,
                    lines.len()
                ));
            }
            if lines[line_idx] != *content {
                return Err(format!(
                    "Line {} mismatch: expected '{}', found '{}'",
                    line_idx + 1,
                    content,
                    lines[line_idx]
                ));
            }
        }

        let mut removed_at_offset: std::collections::HashMap<usize, usize> =
            std::collections::HashMap::new();
        for (i, &offset) in hunk.removed_offsets.iter().enumerate() {
            removed_at_offset.insert(offset, i);
        }

        let mut context_at_offset: std::collections::HashMap<usize, &str> =
            std::collections::HashMap::new();
        for &(offset, ref content) in &hunk.context_lines {
            context_at_offset.insert(offset, content.as_str());
        }

        let mut new_lines: Vec<String> = Vec::new();
        let mut last_replaced_pos: Option<usize> = None;
        for old_offset in 0..hunk.old_count {
            if let Some(&removed_idx) = removed_at_offset.get(&old_offset) {
                if removed_idx < hunk.added.len() {
                    last_replaced_pos = Some(new_lines.len());
                    new_lines.push(hunk.added[removed_idx].clone());
                }
            } else if let Some(&ctx) = context_at_offset.get(&old_offset) {
                new_lines.push(ctx.to_string());
            }
        }

        let consumed = hunk.removed.len().min(hunk.added.len());
        if consumed < hunk.added.len() {
            let insert_at = last_replaced_pos.map_or(new_lines.len(), |p| p + 1);
            for (i, idx) in (consumed..hunk.added.len()).enumerate() {
                new_lines.insert(insert_at + i, hunk.added[idx].clone());
            }
        }

        let remove_end = base.checked_add(hunk.old_count).ok_or_else(|| {
            format!(
                "Hunk range overflow: base {} + count {}",
                base, hunk.old_count
            )
        })?;
        if remove_end > lines.len() {
            return Err(format!(
                "Hunk range {}-{} out of range (file has {} lines)",
                base + 1,
                remove_end,
                lines.len()
            ));
        }

        lines.drain(base..remove_end);

        for (i, line) in new_lines.iter().enumerate() {
            lines.insert(base + i, line.clone());
        }

        Ok(())
    }

    fn backup_path(&self, file_path: &str) -> PathBuf {
        // Use hash to avoid collisions (a/b vs a_b) and sanitize reserved chars
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        file_path.hash(&mut hasher);
        let hash = hasher.finish();
        let sanitized: String = file_path
            .chars()
            .map(|c| match c {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                c if c.is_control() => '_',
                c => c,
            })
            .collect();
        // Truncate sanitized to 100 chars by char boundary to avoid UTF-8 panic
        let short: String = sanitized.chars().take(100).collect();
        self.backup_dir.join(format!("{}_{:016x}.bak", short, hash))
    }
}

#[cfg(test)]
mod tests {
    use super::super::parser::PatchParser;
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn setup() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("llamadev_patch_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn teardown(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_create_new_file() {
        let dir = setup();
        let file = dir.join("new.rs");
        let app = PatchApplicator::new(dir.join("bak"));

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Create,
            content: "fn main() {}".to_string(),
            language: Some("rust".to_string()),
            hunks: vec![],
        };

        let results = app.apply(&[patch]);
        assert!(results[0].success);
        assert!(file.exists());
        assert_eq!(fs::read_to_string(&file).unwrap(), "fn main() {}");

        teardown(&dir);
    }

    #[test]
    fn test_create_fails_if_exists() {
        let dir = setup();
        let file = dir.join("exists.rs");
        fs::write(&file, "old").unwrap();
        let app = PatchApplicator::new(dir.join("bak"));

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Create,
            content: "new".to_string(),
            language: Some("rust".to_string()),
            hunks: vec![],
        };

        let results = app.apply(&[patch]);
        assert!(!results[0].success);
        assert!(
            results[0]
                .error
                .as_ref()
                .unwrap()
                .contains("already exists")
        );

        teardown(&dir);
    }

    #[test]
    fn test_modify_file() {
        let dir = setup();
        let file = dir.join("mod.rs");
        fs::write(&file, "a\nb\nc").unwrap();
        let app = PatchApplicator::new(dir.join("bak"));

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 2,
                old_count: 1,
                new_start: 2,
                new_count: 1,
                removed: vec!["b".to_string()],
                added: vec!["B".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };

        let results = app.apply(&[patch]);
        assert!(results[0].success);
        assert_eq!(fs::read_to_string(&file).unwrap(), "a\nB\nc");

        teardown(&dir);
    }

    #[test]
    fn test_modify_fails_if_not_found() {
        let dir = setup();
        let app = PatchApplicator::new(dir.join("bak"));

        let patch = ParsedPatch {
            file_path: "no_such_file.rs".to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["x".to_string()],
                added: vec!["y".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };

        let results = app.apply(&[patch]);
        assert!(!results[0].success);
        assert!(results[0].error.as_ref().unwrap().contains("not found"));

        teardown(&dir);
    }

    #[test]
    fn test_backup_deleted_on_success() {
        let dir = setup();
        let file = dir.join("backup.rs");
        fs::write(&file, "content").unwrap();
        let bak_dir = dir.join("bak");
        let app = PatchApplicator::new(&bak_dir);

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

        app.apply(&[patch]);
        // Backup should be deleted on success — check no .bak files remain
        let bak_files: Vec<_> = std::fs::read_dir(&bak_dir)
            .map(|it| it.filter_map(|e| e.ok()).collect())
            .unwrap_or_default();
        assert!(bak_files.is_empty(), "backup files should be deleted");

        teardown(&dir);
    }

    #[test]
    fn test_line_mismatch() {
        let dir = setup();
        let file = dir.join("mismatch.rs");
        fs::write(&file, "a\nb\nc").unwrap();
        let app = PatchApplicator::new(dir.join("bak"));

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 2,
                old_count: 1,
                new_start: 2,
                new_count: 1,
                removed: vec!["WRONG".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };

        let results = app.apply(&[patch]);
        assert!(!results[0].success);
        assert!(results[0].error.as_ref().unwrap().contains("mismatch"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "a\nb\nc");

        teardown(&dir);
    }

    #[test]
    fn test_full_flow_with_parser() {
        let dir = setup();
        let file = dir.join("flow.rs");
        fs::write(&file, "fn main() {\n    println!(\"old\");\n}").unwrap();

        let response = format!(
            "```patch\n--- a/{}\n+++ b/{}\n@@ -1,3 +1,3 @@\n fn main() {{\n-    println!(\"old\");\n+    println!(\"new\");\n }}\n```",
            file.to_str().unwrap(),
            file.to_str().unwrap()
        );

        let patches = PatchParser::parse(&response);
        let app = PatchApplicator::new(dir.join("bak"));
        let results = app.apply(&patches);

        assert_eq!(results.len(), 1);
        assert!(results[0].success);
        assert!(fs::read_to_string(&file).unwrap().contains("new"));

        teardown(&dir);
    }

    #[test]
    fn test_multiple_patches_apply() {
        let dir = setup();
        let f1 = dir.join("a.rs");
        let f2 = dir.join("b.rs");
        fs::write(&f1, "a1\na2").unwrap();
        fs::write(&f2, "b1\nb2").unwrap();

        let app = PatchApplicator::new(dir.join("bak"));

        let patches = vec![
            ParsedPatch {
                file_path: f1.to_str().unwrap().to_string(),
                operation: PatchOperation::Modify,
                content: String::new(),
                language: None,
                hunks: vec![Hunk {
                    old_start: 1,
                    old_count: 1,
                    new_start: 1,
                    new_count: 1,
                    removed: vec!["a1".to_string()],
                    added: vec!["A1".to_string()],
                    removed_offsets: vec![0],
                    context_lines: vec![],
                }],
            },
            ParsedPatch {
                file_path: f2.to_str().unwrap().to_string(),
                operation: PatchOperation::Modify,
                content: String::new(),
                language: None,
                hunks: vec![Hunk {
                    old_start: 2,
                    old_count: 1,
                    new_start: 2,
                    new_count: 1,
                    removed: vec!["b2".to_string()],
                    added: vec!["B2".to_string()],
                    removed_offsets: vec![0],
                    context_lines: vec![],
                }],
            },
        ];

        let results = app.apply(&patches);
        assert!(results[0].success);
        assert!(results[1].success);
        assert!(fs::read_to_string(&f1).unwrap().contains("A1"));
        assert!(fs::read_to_string(&f2).unwrap().contains("B2"));

        teardown(&dir);
    }

    #[test]
    fn test_create_rejects_outside_workspace() {
        let dir = setup();
        let outside =
            std::env::temp_dir().join(format!("llamadev_patch_outside_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&outside).unwrap();
        let file = outside.join("evil.rs");

        let app = PatchApplicator::with_workspace_root(dir.join("bak"), &dir);

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Create,
            content: "fn main() {}".to_string(),
            language: Some("rust".to_string()),
            hunks: vec![],
        };

        let results = app.apply(&[patch]);
        assert!(!results[0].success);
        assert!(
            results[0]
                .error
                .as_ref()
                .unwrap()
                .contains("outside workspace")
        );
        assert!(!file.exists());

        teardown(&dir);
        teardown(&outside);
    }

    #[test]
    fn test_modify_rejects_outside_workspace() {
        let dir = setup();
        let outside = std::env::temp_dir().join(format!(
            "llamadev_patch_outside_mod_{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&outside).unwrap();
        let file = outside.join("target.rs");
        fs::write(&file, "old").unwrap();

        let app = PatchApplicator::with_workspace_root(dir.join("bak"), &dir);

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
                removed: vec!["old".to_string()],
                added: vec!["new".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };

        let results = app.apply(&[patch]);
        assert!(!results[0].success);
        assert!(
            results[0]
                .error
                .as_ref()
                .unwrap()
                .contains("outside workspace")
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), "old");

        teardown(&dir);
        teardown(&outside);
    }

    #[test]
    fn test_create_accepts_within_workspace() {
        let dir = setup();
        let file = dir.join("good.rs");

        let app = PatchApplicator::with_workspace_root(dir.join("bak"), &dir);

        let patch = ParsedPatch {
            file_path: file.to_str().unwrap().to_string(),
            operation: PatchOperation::Create,
            content: "fn main() {}".to_string(),
            language: Some("rust".to_string()),
            hunks: vec![],
        };

        let results = app.apply(&[patch]);
        assert!(results[0].success);
        assert!(file.exists());

        teardown(&dir);
    }

    #[test]
    fn test_create_rejects_traversal() {
        let dir = setup();

        let app = PatchApplicator::with_workspace_root(dir.join("bak"), &dir);

        let patch = ParsedPatch {
            file_path: "../../../etc/passwd".to_string(),
            operation: PatchOperation::Create,
            content: "evil".to_string(),
            language: None,
            hunks: vec![],
        };

        let results = app.apply(&[patch]);
        assert!(!results[0].success);
        assert!(results[0].error.as_ref().unwrap().contains("traversal"));

        teardown(&dir);
    }

    #[test]
    fn test_relative_path_resolves_against_workspace_root() {
        let dir = setup();
        let nested = dir.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let app = PatchApplicator::with_workspace_root(dir.join("bak"), &dir);

        let create = ParsedPatch {
            file_path: "nested/created.txt".to_string(),
            operation: PatchOperation::Create,
            content: "hello".to_string(),
            language: None,
            hunks: vec![],
        };
        let results = app.apply(&[create]);
        assert!(results[0].success, "{:?}", results[0].error);
        assert_eq!(
            fs::read_to_string(nested.join("created.txt")).unwrap(),
            "hello"
        );

        let modify = ParsedPatch {
            file_path: "nested/created.txt".to_string(),
            operation: PatchOperation::Modify,
            content: String::new(),
            language: None,
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 1,
                removed: vec!["hello".to_string()],
                added: vec!["world".to_string()],
                removed_offsets: vec![0],
                context_lines: vec![],
            }],
        };
        let results = app.apply(&[modify]);
        assert!(results[0].success, "{:?}", results[0].error);
        assert_eq!(
            fs::read_to_string(nested.join("created.txt")).unwrap(),
            "world"
        );

        teardown(&dir);
    }
}
