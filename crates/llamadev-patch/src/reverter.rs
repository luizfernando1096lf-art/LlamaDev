use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct RevertEntry {
    pub file_path: String,
    pub backup_path: PathBuf,
    pub operation: String,
}

pub struct PatchReverter {
    undo_stack: VecDeque<RevertEntry>,
    backup_dir: PathBuf,
}

impl PatchReverter {
    pub fn new(backup_dir: impl Into<PathBuf>) -> Self {
        let backup_dir = backup_dir.into();
        Self {
            undo_stack: VecDeque::new(),
            backup_dir,
        }
    }

    pub fn push(&mut self, file_path: &str, operation: &str) {
        // Basic traversal check even without workspace_root.
        // Absolute paths are allowed (callers use temp dirs); jail to workspace
        // must be enforced by the caller via validate_within_workspace.
        if file_path.is_empty() || file_path.chars().any(|c| c.is_control()) {
            return;
        }
        let p = std::path::Path::new(file_path);
        for comp in p.components() {
            if comp == std::path::Component::ParentDir {
                // Reject traversal — do not push
                return;
            }
        }
        let backup_path = self.backup_path(file_path);
        self.undo_stack.push_back(RevertEntry {
            file_path: file_path.to_string(),
            backup_path,
            operation: operation.to_string(),
        });
    }

    pub fn revert_last(&mut self) -> anyhow::Result<Option<String>> {
        let Some(entry) = self.undo_stack.pop_back() else {
            return Ok(None);
        };
        Self::restore_entry(&entry)?;
        Ok(Some(entry.file_path))
    }

    pub fn revert_all(&mut self) -> anyhow::Result<Vec<String>> {
        let mut reverted = Vec::new();
        while let Some(path) = self.revert_last()? {
            reverted.push(path);
        }
        Ok(reverted)
    }

    pub fn revert_file(&mut self, file_path: &str) -> anyhow::Result<bool> {
        let Some(idx) = self
            .undo_stack
            .iter()
            .position(|e| e.file_path == file_path)
        else {
            return Ok(false);
        };
        let entry = self.undo_stack.remove(idx).unwrap();
        Self::restore_entry(&entry)?;
        Ok(true)
    }

    /// Restore the backup content atomically via a temp file, then delete the backup.
    fn restore_entry(entry: &RevertEntry) -> anyhow::Result<()> {
        if !entry.backup_path.exists() {
            anyhow::bail!(
                "Backup not found for {}: {}",
                entry.operation,
                entry.file_path
            );
        }

        let content = fs::read_to_string(&entry.backup_path)?;
        let rnd: u64 = {
            use std::collections::hash_map::DefaultHasher;
            use std::hash::{Hash, Hasher};
            let mut h = DefaultHasher::new();
            format!("{:?}{}", std::time::SystemTime::now(), content.len()).hash(&mut h);
            h.finish()
        };
        let tmp = std::path::Path::new(&entry.file_path)
            .with_file_name(format!(".tmp.revert.{:016x}", rnd));
        if std::fs::symlink_metadata(&tmp)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            anyhow::bail!("Temp path is a symlink, refusing revert");
        }

        let write_res = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .and_then(|mut f| {
                use std::io::Write;
                f.write_all(content.as_bytes()).and_then(|_| f.sync_all())
            });
        if let Err(e) = write_res {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }

        if let Err(rename_err) = fs::rename(&tmp, &entry.file_path) {
            // Fallback if rename across filesystems
            if let Err(write_err) = fs::write(&entry.file_path, &content) {
                let _ = fs::remove_file(&tmp);
                return Err(anyhow::anyhow!(
                    "Failed to revert {}: rename failed ({}), write failed ({})",
                    entry.file_path,
                    rename_err,
                    write_err
                ));
            }
        }
        let _ = fs::remove_file(&tmp);
        fs::remove_file(&entry.backup_path)?;
        Ok(())
    }

    pub fn pending_count(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn pending_files(&self) -> Vec<&str> {
        self.undo_stack
            .iter()
            .map(|e| e.file_path.as_str())
            .collect()
    }

    pub fn clear(&mut self) {
        // Delete backup files to avoid secret persistence
        for entry in &self.undo_stack {
            let _ = fs::remove_file(&entry.backup_path);
        }
        self.undo_stack.clear();
    }

    fn backup_path(&self, file_path: &str) -> PathBuf {
        Self::compute_backup_path(&self.backup_dir, file_path)
    }

    fn compute_backup_path(backup_dir: &std::path::Path, file_path: &str) -> PathBuf {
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
        let short: String = sanitized.chars().take(100).collect();
        backup_dir.join(format!("{}_{:016x}.bak", short, hash))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn setup() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("llamadev_reverter_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn teardown(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_revert_last_restores_file() {
        let dir = setup();
        let file = dir.join("test.txt");
        let backup_dir = dir.join("bak");
        fs::create_dir_all(&backup_dir).unwrap();

        fs::write(&file, "original").unwrap();
        let backup_path = PatchReverter::compute_backup_path(&backup_dir, file.to_str().unwrap());
        fs::write(&backup_path, "original").unwrap();

        let mut reverter = PatchReverter::new(&backup_dir);
        reverter.push(file.to_str().unwrap(), "modify");

        fs::write(&file, "modified").unwrap();

        let result = reverter.revert_last().unwrap();
        assert_eq!(result, Some(file.to_str().unwrap().to_string()));
        assert_eq!(fs::read_to_string(&file).unwrap(), "original");
        assert!(!backup_path.exists());

        teardown(&dir);
    }

    #[test]
    fn test_revert_last_empty_stack() {
        let dir = setup();
        let mut reverter = PatchReverter::new(dir.join("bak"));
        assert!(reverter.revert_last().unwrap().is_none());
        teardown(&dir);
    }

    #[test]
    fn test_revert_all() {
        let dir = setup();
        let f1 = dir.join("a.txt");
        let f2 = dir.join("b.txt");
        let backup_dir = dir.join("bak");
        fs::create_dir_all(&backup_dir).unwrap();

        fs::write(&f1, "orig1").unwrap();
        fs::write(&f2, "orig2").unwrap();
        let bak1 = PatchReverter::compute_backup_path(&backup_dir, f1.to_str().unwrap());
        let bak2 = PatchReverter::compute_backup_path(&backup_dir, f2.to_str().unwrap());
        fs::write(&bak1, "orig1").unwrap();
        fs::write(&bak2, "orig2").unwrap();

        let mut reverter = PatchReverter::new(&backup_dir);
        reverter.push(f1.to_str().unwrap(), "modify");
        reverter.push(f2.to_str().unwrap(), "modify");

        fs::write(&f1, "mod1").unwrap();
        fs::write(&f2, "mod2").unwrap();

        let reverted = reverter.revert_all().unwrap();
        assert_eq!(reverted.len(), 2);
        assert_eq!(fs::read_to_string(&f1).unwrap(), "orig1");
        assert_eq!(fs::read_to_string(&f2).unwrap(), "orig2");
        assert_eq!(reverter.pending_count(), 0);

        teardown(&dir);
    }

    #[test]
    fn test_revert_file_by_path() {
        let dir = setup();
        let f1 = dir.join("a.txt");
        let f2 = dir.join("b.txt");
        let backup_dir = dir.join("bak");
        fs::create_dir_all(&backup_dir).unwrap();

        fs::write(&f1, "orig1").unwrap();
        fs::write(&f2, "orig2").unwrap();
        let bak1 = PatchReverter::compute_backup_path(&backup_dir, f1.to_str().unwrap());
        let bak2 = PatchReverter::compute_backup_path(&backup_dir, f2.to_str().unwrap());
        fs::write(&bak1, "orig1").unwrap();
        fs::write(&bak2, "orig2").unwrap();

        let mut reverter = PatchReverter::new(&backup_dir);
        reverter.push(f1.to_str().unwrap(), "modify");
        reverter.push(f2.to_str().unwrap(), "modify");

        fs::write(&f1, "mod1").unwrap();
        fs::write(&f2, "mod2").unwrap();

        let found = reverter.revert_file(f1.to_str().unwrap()).unwrap();
        assert!(found);
        assert_eq!(fs::read_to_string(&f1).unwrap(), "orig1");
        assert_eq!(fs::read_to_string(&f2).unwrap(), "mod2");
        assert_eq!(reverter.pending_count(), 1);

        teardown(&dir);
    }

    #[test]
    fn test_revert_file_not_found() {
        let dir = setup();
        let mut reverter = PatchReverter::new(dir.join("bak"));
        let found = reverter.revert_file("nonexistent.txt").unwrap();
        assert!(!found);
        teardown(&dir);
    }

    #[test]
    fn test_pending_files() {
        let dir = setup();
        let mut reverter = PatchReverter::new(dir.join("bak"));
        reverter.push("a.txt", "modify");
        reverter.push("b.txt", "create");
        assert_eq!(reverter.pending_files(), vec!["a.txt", "b.txt"]);
        teardown(&dir);
    }

    #[test]
    fn test_clear() {
        let dir = setup();
        let mut reverter = PatchReverter::new(dir.join("bak"));
        reverter.push("a.txt", "modify");
        reverter.push("b.txt", "create");
        reverter.clear();
        assert_eq!(reverter.pending_count(), 0);
        teardown(&dir);
    }
}
