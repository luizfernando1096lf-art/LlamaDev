use std::path::{Path, PathBuf};

use llamadev_permission::{
    PermissionDecision, PermissionProvider, PermissionRequest, RiskLevel, SensitiveAction,
};

const IGNORED_DIRS: &[&str] = &[".git", "bin", "obj", "node_modules", ".vs", ".idea"];

#[derive(Debug, Clone)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref().canonicalize()?;

        if !path.exists() {
            anyhow::bail!("Directory does not exist: {}", path.display());
        }

        if !path.is_dir() {
            anyhow::bail!("Path is not a directory: {}", path.display());
        }

        Ok(Self { root: path })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn name(&self) -> Option<&str> {
        self.root.file_name().and_then(|n| n.to_str())
    }

    pub fn list_files(&self) -> anyhow::Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        self.walk_dir(&self.root, &mut files)?;
        Ok(files)
    }

    fn walk_dir(&self, dir: &Path, files: &mut Vec<PathBuf>) -> anyhow::Result<()> {
        if dir.is_dir() {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let file_type = entry.file_type()?;
                let path = entry.path();

                if file_type.is_symlink() {
                    continue;
                }

                if file_type.is_dir() {
                    if let Some(name) = path.file_name() {
                        let lower = name.to_string_lossy().to_lowercase();
                        if IGNORED_DIRS.iter().any(|d| d.to_lowercase() == lower) {
                            continue;
                        }
                    }
                    self.walk_dir(&path, files)?;
                } else {
                    files.push(path);
                }
            }
        }
        Ok(())
    }

    pub fn read_file(&self, path: impl AsRef<Path>) -> anyhow::Result<String> {
        let path = path.as_ref();
        self.validate_within_workspace(path)?;

        let full_path = if path.is_relative() {
            self.root.join(path)
        } else {
            path.to_path_buf()
        };

        // Resolve canonical path and ensure still within workspace (symlink check)
        let canonical = full_path
            .canonicalize()
            .map_err(|e| anyhow::anyhow!("Cannot resolve file '{}': {}", path.display(), e))?;
        if !canonical.starts_with(&self.root) {
            anyhow::bail!(
                "Path '{}' resolves outside workspace root '{}'",
                path.display(),
                self.root.display()
            );
        }
        // Reject symlink file itself (even if target inside, TOCTOU risk)
        let meta = std::fs::symlink_metadata(&full_path)?;
        if meta.file_type().is_symlink() {
            anyhow::bail!("Path '{}' is a symlink and is rejected", path.display());
        }

        if !canonical.exists() {
            anyhow::bail!("File does not exist: {}", path.display());
        }

        if !canonical.is_file() {
            anyhow::bail!("Path is not a file: {}", path.display());
        }

        // Size limit 10 MiB to prevent OOM
        let metadata = std::fs::metadata(&canonical)?;
        if metadata.len() > 10 * 1024 * 1024 {
            anyhow::bail!(
                "File too large ({} bytes, limit 10 MiB): {}",
                metadata.len(),
                path.display()
            );
        }

        let bytes = std::fs::read(&canonical)?;

        match String::from_utf8(bytes) {
            Ok(content) => Ok(content),
            Err(e) => {
                let valid_up_to = e.utf8_error().valid_up_to();
                anyhow::bail!(
                    "File is not valid UTF-8: {} (invalid at byte {})",
                    path.display(),
                    valid_up_to
                );
            }
        }
    }

    pub fn write_file(&self, path: impl AsRef<Path>, content: &str) -> anyhow::Result<()> {
        let path = path.as_ref();
        self.validate_within_workspace(path)?;

        let full_path = if path.is_relative() {
            self.root.join(path)
        } else {
            path.to_path_buf()
        };

        // Ensure parent is within workspace and not a symlink
        if let Some(parent) = full_path.parent() {
            // Validate parent is within workspace (check symlink)
            let _parent_rel = parent.strip_prefix(&self.root).unwrap_or(parent);
            // Use validate for parent as well (if parent is inside workspace, it must pass)
            // For new files parent may not exist yet — validate the logical path
            self.validate_within_workspace(path)?;
            // Check existing parent components are not symlinks
            self.ensure_no_symlink_in_path(parent)?;
            std::fs::create_dir_all(parent)?;
            // After creation, re-validate that parent still resolves inside workspace
            if parent.exists() {
                let canon_parent = parent.canonicalize().map_err(|e| {
                    anyhow::anyhow!("Cannot resolve parent '{}': {}", parent.display(), e)
                })?;
                if !canon_parent.starts_with(&self.root) {
                    anyhow::bail!("Parent '{}' resolves outside workspace", parent.display());
                }
            }
        }

        // Atomic write via temp file with random suffix
        let temp_path = {
            let file_name = full_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("tmp");
            let rnd: u64 = {
                use std::collections::hash_map::DefaultHasher;
                use std::hash::{Hash, Hasher};
                let mut h = DefaultHasher::new();
                format!("{:?}{:?}", std::time::SystemTime::now(), content.len()).hash(&mut h);
                h.finish()
            };
            full_path.with_file_name(format!("{}.llamadev.tmp.{}", file_name, rnd))
        };

        if std::fs::symlink_metadata(&temp_path)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            anyhow::bail!("Temp path '{}' is a symlink, refusing", temp_path.display());
        }
        let write_res = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
            .and_then(|mut f| {
                use std::io::Write;
                f.write_all(content.as_bytes()).and_then(|_| f.sync_all())
            });
        if let Err(e) = write_res {
            let _ = std::fs::remove_file(&temp_path);
            return Err(e.into());
        }
        match std::fs::rename(&temp_path, &full_path) {
            Ok(()) => Ok(()),
            Err(e) => {
                let _ = std::fs::remove_file(&temp_path);
                Err(e.into())
            }
        }
    }

    pub fn write_file_checked(
        &self,
        path: impl AsRef<Path>,
        content: &str,
        provider: &dyn PermissionProvider,
        is_new_file: bool,
    ) -> anyhow::Result<()> {
        let path = path.as_ref();
        let full_path = if path.is_relative() {
            self.root.join(path)
        } else {
            path.to_path_buf()
        };

        let (action, risk) = if is_new_file {
            (SensitiveAction::ModifySystemFiles, RiskLevel::Low)
        } else {
            (SensitiveAction::ModifySystemFiles, RiskLevel::Medium)
        };
        let description = if is_new_file {
            format!("Create file: {}", full_path.display())
        } else {
            format!("Modify file: {}", full_path.display())
        };

        let request = PermissionRequest::new(
            action,
            &description,
            "File modification requested by agent",
            "File content will be changed on disk",
            risk,
        )
        .with_path(full_path.to_string_lossy());

        match provider.request_permission(&request) {
            PermissionDecision::AcceptOnce | PermissionDecision::AcceptAlways => {}
            PermissionDecision::Cancel => {
                anyhow::bail!("Permission denied for file write: {}", full_path.display());
            }
        }

        self.write_file(path, content)
    }

    fn ensure_no_symlink_in_path(&self, path: &Path) -> anyhow::Result<()> {
        // Walk existing prefix of path and reject any symlink component
        let mut current = PathBuf::new();
        for comp in path.components() {
            current.push(comp.as_os_str());
            if current.exists() {
                let meta = std::fs::symlink_metadata(&current)?;
                if meta.file_type().is_symlink() {
                    anyhow::bail!(
                        "Path '{}' contains symlink component '{}' and is rejected",
                        path.display(),
                        current.display()
                    );
                }
            }
        }
        Ok(())
    }

    pub fn validate_within_workspace(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let path = path.as_ref();

        // Reject empty and control chars
        if path.as_os_str().is_empty() {
            anyhow::bail!("Path is empty and is rejected");
        }

        // Check components: reject ParentDir (..), reject CurDir (.) except single dot
        for component in path.components() {
            match component {
                std::path::Component::ParentDir => {
                    anyhow::bail!(
                        "Path '{}' contains '..' traversal and is rejected",
                        path.display()
                    );
                }
                std::path::Component::CurDir
                    // Allow single "." but reject embedded "./" like "a/./b"
                    if path.as_os_str() != "." => {
                        anyhow::bail!(
                            "Path '{}' contains '.' component and is rejected",
                            path.display()
                        );
                    }
                _ => {}
            }
        }

        // Root is already canonicalized at open, use directly (avoid TOCTOU double canonicalize)
        let canonical_root = &self.root;

        if path.is_relative() {
            let full = canonical_root.join(path);
            // If full or its parent exists, canonicalize longest existing prefix
            let (ancestor, suffix) = Self::split_existing_prefix(&full);
            if let Some(anc) = ancestor {
                let canon_anc = anc.canonicalize().map_err(|e| {
                    anyhow::anyhow!("Cannot resolve ancestor '{}': {}", anc.display(), e)
                })?;
                if !canon_anc.starts_with(canonical_root) {
                    anyhow::bail!(
                        "Path '{}' resolves outside workspace root '{}'",
                        path.display(),
                        self.root.display()
                    );
                }
                let reconstructed = if suffix.as_os_str().is_empty() {
                    canon_anc
                } else {
                    canon_anc.join(suffix)
                };
                if !reconstructed.starts_with(canonical_root) {
                    anyhow::bail!(
                        "Path '{}' resolves outside workspace root '{}'",
                        path.display(),
                        self.root.display()
                    );
                }
                // Check symlink in existing part
                self.ensure_no_symlink_in_path(&full)?;
                return Ok(());
            }
            // No existing ancestor (should not happen, root exists)
            if full.starts_with(canonical_root) {
                return Ok(());
            }
            anyhow::bail!(
                "Path '{}' resolves outside workspace root '{}'",
                path.display(),
                self.root.display()
            );
        }

        // Absolute path
        // Find longest existing prefix
        let (ancestor, suffix) = Self::split_existing_prefix(path);
        let canonical = if let Some(anc) = ancestor {
            let canon_anc = anc
                .canonicalize()
                .map_err(|e| anyhow::anyhow!("Cannot resolve path '{}': {}", path.display(), e))?;
            if suffix.as_os_str().is_empty() {
                canon_anc
            } else {
                // Need file_name validation — reject empty file_name (e.g., "/")
                let file_name = path.file_name().ok_or_else(|| {
                    anyhow::anyhow!("Path '{}' has no file name and is rejected", path.display())
                })?;
                if file_name.is_empty() {
                    anyhow::bail!("Path '{}' has empty file name", path.display());
                }
                canon_anc.join(suffix)
            }
        } else {
            // No existing ancestor at all — try parent canonicalize fallback
            if let Some(parent) = path.parent() {
                let canon_parent = parent.canonicalize().map_err(|e| {
                    anyhow::anyhow!("Cannot resolve path '{}': {}", path.display(), e)
                })?;
                let fname = path
                    .file_name()
                    .ok_or_else(|| anyhow::anyhow!("Path '{}' has no file name", path.display()))?;
                canon_parent.join(fname)
            } else {
                anyhow::bail!("Cannot resolve path '{}': no parent", path.display());
            }
        };

        if !canonical.starts_with(canonical_root) {
            anyhow::bail!(
                "Path '{}' is outside workspace root '{}'",
                path.display(),
                self.root.display()
            );
        }

        // Reject symlink in the full absolute path if it exists
        if path.exists() {
            self.ensure_no_symlink_in_path(path)?;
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

    pub fn is_within_workspace(&self, path: impl AsRef<Path>) -> bool {
        self.validate_within_workspace(path).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_open_existing_directory() {
        let dir = std::env::temp_dir().join("llamadev_test_workspace");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        assert_eq!(ws.root(), dir.canonicalize().unwrap().as_path());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_open_nonexistent_directory() {
        let result = Workspace::open("/nonexistent/path");
        assert!(result.is_err());
    }

    #[test]
    fn test_open_file_not_directory() {
        let file = std::env::temp_dir().join("llamadev_test_file.txt");
        fs::write(&file, "test").unwrap();

        let result = Workspace::open(&file);
        assert!(result.is_err());

        fs::remove_file(&file).unwrap();
    }

    #[test]
    fn test_workspace_name() {
        let dir = std::env::temp_dir().join("llamadev_test_project");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        assert_eq!(ws.name(), Some("llamadev_test_project"));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_read_utf8_file() {
        let dir = std::env::temp_dir().join("llamadev_test_read_utf8");
        fs::create_dir_all(&dir).unwrap();

        let file_path = dir.join("test.txt");
        fs::write(&file_path, "Hello, World!").unwrap();

        let ws = Workspace::open(&dir).unwrap();
        let content = ws.read_file("test.txt").unwrap();
        assert_eq!(content, "Hello, World!");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_read_file_not_found() {
        let dir = std::env::temp_dir().join("llamadev_test_read_notfound");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        let result = ws.read_file("nonexistent.txt");
        assert!(result.is_err());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_read_non_utf8_file() {
        let dir = std::env::temp_dir().join("llamadev_test_read_nonutf8");
        fs::create_dir_all(&dir).unwrap();

        let file_path = dir.join("binary.bin");
        fs::write(&file_path, [0xFF, 0xFE, 0x00, 0x01]).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        let result = ws.read_file("binary.bin");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not valid UTF-8"));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_list_files_basic() {
        let dir = std::env::temp_dir().join("llamadev_test_list_files");
        fs::create_dir_all(&dir).unwrap();

        fs::write(dir.join("file1.txt"), "a").unwrap();
        fs::write(dir.join("file2.rs"), "b").unwrap();
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("sub").join("file3.txt"), "c").unwrap();

        let ws = Workspace::open(&dir).unwrap();
        let files = ws.list_files().unwrap();

        assert_eq!(files.len(), 3);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_list_files_ignores_directories() {
        let dir = std::env::temp_dir().join("llamadev_test_list_ignored");
        fs::create_dir_all(&dir).unwrap();

        fs::write(dir.join("keep.txt"), "a").unwrap();

        for ignored in IGNORED_DIRS {
            let ignored_dir = dir.join(ignored);
            fs::create_dir_all(&ignored_dir).unwrap();
            fs::write(ignored_dir.join("hidden.txt"), "x").unwrap();
        }

        let ws = Workspace::open(&dir).unwrap();
        let files = ws.list_files().unwrap();

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file_name().unwrap(), "keep.txt");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_write_new_file() {
        let dir = std::env::temp_dir().join("llamadev_test_write_new");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        ws.write_file("new_file.txt", "hello").unwrap();

        let content = fs::read_to_string(dir.join("new_file.txt")).unwrap();
        assert_eq!(content, "hello");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_write_replace_existing() {
        let dir = std::env::temp_dir().join("llamadev_test_write_replace");
        fs::create_dir_all(&dir).unwrap();

        fs::write(dir.join("file.txt"), "old").unwrap();

        let ws = Workspace::open(&dir).unwrap();
        ws.write_file("file.txt", "new").unwrap();

        let content = fs::read_to_string(dir.join("file.txt")).unwrap();
        assert_eq!(content, "new");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_write_creates_parent_dirs() {
        let dir = std::env::temp_dir().join("llamadev_test_write_parent");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        ws.write_file("a/b/c/file.txt", "nested").unwrap();

        let content = fs::read_to_string(dir.join("a/b/c/file.txt")).unwrap();
        assert_eq!(content, "nested");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_write_atomic_no_temp_left_on_success() {
        let dir = std::env::temp_dir().join("llamadev_test_write_atomic");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        ws.write_file("file.txt", "content").unwrap();

        // No temp files should remain (any file containing .llamadev.tmp)
        let has_tmp = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().contains(".llamadev.tmp"));
        assert!(!has_tmp);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_within_workspace_relative_path() {
        let dir = std::env::temp_dir().join("llamadev_test_validate_relative");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        assert!(ws.validate_within_workspace("src/main.rs").is_ok());
        assert!(ws.validate_within_workspace("a/b/c/file.txt").is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_within_workspace_absolute_inside() {
        let dir = std::env::temp_dir().join("llamadev_test_validate_abs_inside");
        fs::create_dir_all(dir.join("src")).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        let inside = dir.join("src/main.rs");
        assert!(ws.validate_within_workspace(&inside).is_ok());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_within_workspace_absolute_outside() {
        let dir = std::env::temp_dir().join("llamadev_test_validate_abs_outside");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        let outside = std::env::temp_dir().join("totally_different_dir/file.txt");
        assert!(ws.validate_within_workspace(&outside).is_err());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_validate_within_workspace_traversal_attack() {
        let dir = std::env::temp_dir().join("llamadev_test_validate_traversal");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        assert!(ws.validate_within_workspace("../../../etc/passwd").is_err());
        assert!(ws.validate_within_workspace("../../some_file.txt").is_err());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_is_within_workspace() {
        let dir = std::env::temp_dir().join("llamadev_test_is_within");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        assert!(ws.is_within_workspace("src/main.rs"));
        assert!(!ws.is_within_workspace("../../../etc/passwd"));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_write_file_rejects_outside_workspace() {
        let dir = std::env::temp_dir().join("llamadev_test_write_outside");
        fs::create_dir_all(&dir).unwrap();

        let ws = Workspace::open(&dir).unwrap();
        let outside_path = std::env::temp_dir().join("escaped_file.txt");
        let result = ws.write_file(&outside_path, "should not write");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("outside workspace")
        );

        fs::remove_dir_all(&dir).unwrap();
    }
}
