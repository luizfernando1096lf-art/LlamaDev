use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

use llamadev_workspace::Workspace;

#[derive(Debug, Clone)]
pub struct FileIndexEntry {
    pub path: String,
    pub size_bytes: u64,
    pub modified: SystemTime,
    pub extension: String,
    pub language: String,
}

#[derive(Debug, Clone)]
pub struct DirEntry {
    pub path: String,
    pub file_count: usize,
}

#[derive(Debug, Clone)]
pub struct WorkspaceIndex {
    files: Vec<FileIndexEntry>,
    dirs: Vec<DirEntry>,
    languages: HashMap<String, usize>,
    total_size: u64,
}

impl WorkspaceIndex {
    pub fn build(workspace: &Workspace) -> anyhow::Result<Self> {
        let root = workspace.root().to_path_buf();
        let abs_files = workspace.list_files()?;

        let mut files = Vec::new();
        let mut dir_counts: HashMap<String, usize> = HashMap::new();

        for abs_path in &abs_files {
            let metadata = std::fs::metadata(abs_path)?;
            let size = metadata.len();
            let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);

            let rel_path = abs_path
                .strip_prefix(&root)
                .unwrap_or(abs_path)
                .to_string_lossy()
                .to_string();

            let extension = abs_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();

            let language = Self::detect_language(abs_path, &extension);

            files.push(FileIndexEntry {
                path: rel_path.clone(),
                size_bytes: size,
                modified,
                extension,
                language,
            });

            if let Some(parent) = abs_path.parent()
                && parent != root
            {
                let dir_rel = parent
                    .strip_prefix(&root)
                    .unwrap_or(parent)
                    .to_string_lossy()
                    .to_string();
                *dir_counts.entry(dir_rel).or_insert(0) += 1;
            }
        }

        let mut languages: HashMap<String, usize> = HashMap::new();
        let mut total_size = 0u64;
        for file in &files {
            *languages.entry(file.language.clone()).or_insert(0) += 1;
            total_size += file.size_bytes;
        }

        let mut dirs: Vec<DirEntry> = dir_counts
            .into_iter()
            .map(|(path, file_count)| DirEntry { path, file_count })
            .collect();
        dirs.sort_by(|a, b| a.path.cmp(&b.path));

        Ok(Self {
            files,
            dirs,
            languages,
            total_size,
        })
    }

    fn detect_language(path: &Path, extension: &str) -> String {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_lowercase();

        match extension {
            "rs" => "Rust".to_string(),
            "py" => "Python".to_string(),
            "js" => "JavaScript".to_string(),
            "ts" => "TypeScript".to_string(),
            "jsx" => "React (JSX)".to_string(),
            "tsx" => "React (TSX)".to_string(),
            "java" => "Java".to_string(),
            "kt" => "Kotlin".to_string(),
            "go" => "Go".to_string(),
            "c" | "h" => "C".to_string(),
            "cpp" | "hpp" | "cc" | "cxx" => "C++".to_string(),
            "cs" => "C#".to_string(),
            "vb" => "VB.NET".to_string(),
            "fs" => "F#".to_string(),
            "rb" => "Ruby".to_string(),
            "php" => "PHP".to_string(),
            "swift" => "Swift".to_string(),
            "m" => "Objective-C".to_string(),
            "html" | "htm" => "HTML".to_string(),
            "css" => "CSS".to_string(),
            "scss" => "SCSS".to_string(),
            "less" => "Less".to_string(),
            "json" => "JSON".to_string(),
            "yaml" | "yml" => "YAML".to_string(),
            "toml" => "TOML".to_string(),
            "xml" => "XML".to_string(),
            "sql" => "SQL".to_string(),
            "sh" | "bash" | "zsh" | "fish" => "Shell".to_string(),
            "md" | "markdown" => "Markdown".to_string(),
            "txt" => "Text".to_string(),
            "proto" => "Protocol Buffers".to_string(),
            "graphql" | "gql" => "GraphQL".to_string(),
            "ini" | "cfg" | "conf" => "Config".to_string(),
            "env" => "Environment".to_string(),
            _ => {
                if file_name == "dockerfile" {
                    "Dockerfile".to_string()
                } else if file_name == "makefile" || file_name == "cmakelists.txt" {
                    "CMake".to_string()
                } else if file_name == ".gitignore" || file_name == ".dockerignore" {
                    "Ignore".to_string()
                } else {
                    "Unknown".to_string()
                }
            }
        }
    }

    pub fn files(&self) -> &[FileIndexEntry] {
        &self.files
    }

    pub fn dirs(&self) -> &[DirEntry] {
        &self.dirs
    }

    pub fn languages(&self) -> &HashMap<String, usize> {
        &self.languages
    }

    pub fn total_size(&self) -> u64 {
        self.total_size
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    pub fn dir_count(&self) -> usize {
        self.dirs.len()
    }

    pub fn files_by_language(&self, language: &str) -> Vec<&FileIndexEntry> {
        self.files
            .iter()
            .filter(|f| f.language.eq_ignore_ascii_case(language))
            .collect()
    }

    pub fn files_by_extension(&self, extension: &str) -> Vec<&FileIndexEntry> {
        self.files
            .iter()
            .filter(|f| f.extension == extension)
            .collect()
    }

    pub fn largest_files(&self, limit: usize) -> Vec<&FileIndexEntry> {
        let mut sorted: Vec<&FileIndexEntry> = self.files.iter().collect();
        sorted.sort_by_key(|f| std::cmp::Reverse(f.size_bytes));
        sorted.into_iter().take(limit).collect()
    }

    pub fn recently_modified(&self, limit: usize) -> Vec<&FileIndexEntry> {
        let mut sorted: Vec<&FileIndexEntry> = self.files.iter().collect();
        sorted.sort_by_key(|f| std::cmp::Reverse(f.modified));
        sorted.into_iter().take(limit).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn create_test_workspace() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("llamadev_index_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::create_dir_all(dir.join("tests")).unwrap();
        fs::create_dir_all(dir.join("docs")).unwrap();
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
        fs::write(dir.join("src/utils.py"), "def helper():\n    pass").unwrap();
        fs::write(dir.join("tests/test_main.rs"), "#[test]\nfn it_works() {}").unwrap();
        fs::write(dir.join("docs/README.md"), "# Test Project\n\nA test.").unwrap();
        fs::write(dir.join("config.toml"), "[package]\nname = \"test\"").unwrap();
        fs::write(dir.join("data.json"), "{\"key\": \"value\"}").unwrap();
        fs::write(dir.join("style.css"), "body { margin: 0; }").unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/config"), "git config").unwrap();
        dir
    }

    #[test]
    fn test_index_builds() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        assert!(index.file_count() >= 7);
        assert!(index.dir_count() >= 2);
        assert!(index.total_size() > 0);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_index_detects_languages() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        let languages = index.languages();
        assert!(languages.contains_key("Rust"), "Should detect Rust");
        assert!(languages.contains_key("Python"), "Should detect Python");
        assert!(languages.contains_key("Markdown"), "Should detect Markdown");
        assert!(languages.contains_key("TOML"), "Should detect TOML");
        assert!(languages.contains_key("JSON"), "Should detect JSON");
        assert!(languages.contains_key("CSS"), "Should detect CSS");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_index_excludes_git() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        for file in index.files() {
            assert!(
                !file.path.starts_with(".git/"),
                "Should not index .git files"
            );
        }

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_index_file_metadata() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        let main_rs = index
            .files()
            .iter()
            .find(|f| f.path == "src\\main.rs")
            .or_else(|| index.files().iter().find(|f| f.path == "src/main.rs"))
            .unwrap();
        assert_eq!(main_rs.language, "Rust");
        assert_eq!(main_rs.extension, "rs");
        assert!(main_rs.size_bytes > 0);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_index_dirs_collected() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        let src_dir = index
            .dirs()
            .iter()
            .find(|d| d.path == "src" || d.path == "src\\");
        assert!(src_dir.is_some(), "Should find src dir");
        assert!(
            src_dir.unwrap().file_count >= 2,
            "src should have >= 2 files"
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_index_empty_workspace() {
        let dir =
            std::env::temp_dir().join(format!("llamadev_index_empty_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let workspace = Workspace::open(&dir).unwrap();

        let index = WorkspaceIndex::build(&workspace).unwrap();

        assert_eq!(index.file_count(), 0);
        assert_eq!(index.dir_count(), 0);
        assert_eq!(index.total_size(), 0);
        assert!(index.languages().is_empty());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_files_by_language() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        let rust_files = index.files_by_language("Rust");
        assert!(rust_files.len() >= 3, "Should find >= 3 Rust files");

        let python_files = index.files_by_language("Python");
        assert_eq!(python_files.len(), 1);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_files_by_extension() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        let rs_files = index.files_by_extension("rs");
        assert!(rs_files.len() >= 3);

        let py_files = index.files_by_extension("py");
        assert_eq!(py_files.len(), 1);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_largest_files() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        let top3 = index.largest_files(3);
        assert_eq!(top3.len(), 3);
        assert!(top3[0].size_bytes >= top3[1].size_bytes);
        assert!(top3[1].size_bytes >= top3[2].size_bytes);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_recently_modified() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        let recent = index.recently_modified(3);
        assert_eq!(recent.len(), 3);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_index_paths_are_relative() {
        let dir = create_test_workspace();
        let workspace = Workspace::open(&dir).unwrap();
        let index = WorkspaceIndex::build(&workspace).unwrap();

        for file in index.files() {
            assert!(
                !Path::new(&file.path).is_absolute(),
                "Paths should be relative"
            );
        }

        fs::remove_dir_all(&dir).unwrap();
    }
}
