use std::path::Path;

const DEFAULT_IGNORED_DIRS: &[&str] = &[
    ".git",
    "bin",
    "obj",
    "node_modules",
    ".vs",
    ".idea",
    "target",
    "dist",
    "build",
    ".next",
    "__pycache__",
];

const BINARY_EXTENSIONS: &[&str] = &[
    "exe", "dll", "so", "dylib", "bin", "o", "obj", "png", "jpg", "jpeg", "gif", "bmp", "ico",
    "webp", "mp3", "mp4", "wav", "avi", "mov", "mkv", "zip", "tar", "gz", "rar", "7z", "pdf",
    "doc", "docx", "xls", "xlsx", "woff", "woff2", "ttf", "otf", "eot",
];

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "rs",
    "py",
    "js",
    "ts",
    "jsx",
    "tsx",
    "java",
    "kt",
    "go",
    "c",
    "cpp",
    "h",
    "hpp",
    "cs",
    "vb",
    "fs",
    "rb",
    "php",
    "swift",
    "m",
    "html",
    "css",
    "scss",
    "less",
    "json",
    "yaml",
    "yml",
    "toml",
    "xml",
    "sql",
    "sh",
    "bash",
    "zsh",
    "fish",
    "md",
    "txt",
    "rst",
    "proto",
    "graphql",
    "gql",
    "dockerfile",
    "makefile",
    "cmake",
    "ini",
    "cfg",
    "conf",
    "env",
];

#[derive(Debug, Clone)]
pub struct SelectorConfig {
    pub ignored_dirs: Vec<String>,
    pub binary_extensions: Vec<String>,
    pub supported_extensions: Vec<String>,
    pub max_file_size_bytes: u64,
}

impl Default for SelectorConfig {
    fn default() -> Self {
        Self {
            ignored_dirs: DEFAULT_IGNORED_DIRS.iter().map(|s| s.to_string()).collect(),
            binary_extensions: BINARY_EXTENSIONS.iter().map(|s| s.to_string()).collect(),
            supported_extensions: SUPPORTED_EXTENSIONS.iter().map(|s| s.to_string()).collect(),
            max_file_size_bytes: 100 * 1024, // 100 KB
        }
    }
}

pub struct FileSelector {
    config: SelectorConfig,
}

impl FileSelector {
    pub fn new(config: SelectorConfig) -> Self {
        Self { config }
    }

    pub fn select(&self, files: Vec<String>) -> Vec<String> {
        files.into_iter().filter(|f| self.is_eligible(f)).collect()
    }

    fn is_eligible(&self, path: &str) -> bool {
        let p = Path::new(path);

        if self.has_ignored_dir(p) {
            return false;
        }

        if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            let ext_lower = ext.to_lowercase();
            if self
                .config
                .binary_extensions
                .iter()
                .any(|e| e.to_lowercase() == ext_lower)
            {
                return false;
            }
        }

        if !self.is_supported(p) {
            return false;
        }

        true
    }

    fn has_ignored_dir(&self, path: &Path) -> bool {
        for component in path.components() {
            if let std::path::Component::Normal(name) = component
                && let Some(name_str) = name.to_str()
            {
                let lower = name_str.to_lowercase();
                if self
                    .config
                    .ignored_dirs
                    .iter()
                    .any(|d| d.to_lowercase() == lower)
                {
                    return true;
                }
            }
        }
        false
    }

    fn is_supported(&self, path: &Path) -> bool {
        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(name) => name.to_lowercase(),
            None => return false,
        };

        let special_files = [
            "dockerfile",
            "makefile",
            "cmakelists.txt",
            ".gitignore",
            ".dockerignore",
            ".env",
        ];

        if special_files.contains(&file_name.as_str()) {
            return true;
        }

        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext_lower = ext.to_lowercase();
            self.config
                .supported_extensions
                .iter()
                .any(|e| e.to_lowercase() == ext_lower)
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_ignored_dirs() {
        let selector = FileSelector::new(SelectorConfig::default());
        let files = vec![
            "src/main.rs".to_string(),
            ".git/config".to_string(),
            "node_modules/pkg/index.js".to_string(),
            "bin/output.exe".to_string(),
        ];

        let result = selector.select(files);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], "src/main.rs");
    }

    #[test]
    fn test_filter_binary_extensions() {
        let selector = FileSelector::new(SelectorConfig::default());
        let files = vec![
            "src/main.rs".to_string(),
            "image.png".to_string(),
            "data.zip".to_string(),
            "font.woff2".to_string(),
        ];

        let result = selector.select(files);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], "src/main.rs");
    }

    #[test]
    fn test_filter_unsupported_extensions() {
        let selector = FileSelector::new(SelectorConfig::default());
        let files = vec![
            "src/main.rs".to_string(),
            "data.xyz".to_string(),
            "unknown.abc".to_string(),
        ];

        let result = selector.select(files);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], "src/main.rs");
    }

    #[test]
    fn test_supported_extensions() {
        let selector = FileSelector::new(SelectorConfig::default());
        let files = vec![
            "main.rs".to_string(),
            "app.py".to_string(),
            "index.ts".to_string(),
            "style.css".to_string(),
            "config.json".to_string(),
            "readme.md".to_string(),
        ];

        let result = selector.select(files);
        assert_eq!(result.len(), 6);
    }

    #[test]
    fn test_special_files() {
        let selector = FileSelector::new(SelectorConfig::default());
        let files = vec![
            "Dockerfile".to_string(),
            "Makefile".to_string(),
            ".gitignore".to_string(),
            ".env".to_string(),
        ];

        let result = selector.select(files);
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn test_custom_config() {
        let config = SelectorConfig {
            ignored_dirs: vec!["custom_dir".to_string()],
            supported_extensions: vec!["txt".to_string()],
            ..Default::default()
        };
        let selector = FileSelector::new(config);

        let files = vec![
            "readme.txt".to_string(),
            "custom_dir/file.txt".to_string(),
            "main.rs".to_string(),
        ];

        let result = selector.select(files);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], "readme.txt");
    }
}
