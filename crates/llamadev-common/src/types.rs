use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct FilePath(pub PathBuf);

impl FilePath {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    pub fn extension(&self) -> Option<&str> {
        self.0.extension().and_then(|e| e.to_str())
    }

    pub fn file_name(&self) -> Option<&str> {
        self.0.file_name().and_then(|n| n.to_str())
    }

    pub fn is_relative(&self) -> bool {
        self.0.is_relative()
    }

    /// Joins a child path, sanitizing traversal attempts.
    /// If `child` contains `..`, absolute path, or control chars, only its file_name is used.
    pub fn join(&self, child: &str) -> FilePath {
        let p = Path::new(child);
        if child.contains("..")
            || p.is_absolute()
            || child.chars().any(|c| {
                c.is_control()
                    || c == ':'
                    || c == '*'
                    || c == '?'
                    || c == '"'
                    || c == '<'
                    || c == '>'
                    || c == '|'
            })
        {
            // Fall back to file_name only to avoid traversal
            if let Some(name) = p.file_name().and_then(|n| n.to_str())
                && !name.contains("..")
                && !name.is_empty()
            {
                return FilePath(self.0.join(name));
            }
            // Fully rejected — return self
            return self.clone();
        }
        FilePath(self.0.join(child))
    }

    /// Checked join that returns error on traversal/absolute/control chars.
    pub fn try_join(&self, child: &str) -> Result<FilePath, String> {
        let p = Path::new(child);
        if child.contains("..") {
            return Err(format!("Child '{}' contains '..' traversal", child));
        }
        if p.is_absolute() {
            return Err(format!("Child '{}' is absolute", child));
        }
        if child.chars().any(|c| c.is_control()) {
            return Err(format!("Child '{}' contains control chars", child));
        }
        Ok(FilePath(self.0.join(child)))
    }
}

impl fmt::Display for FilePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.display())
    }
}

impl FromStr for FilePath {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(PathBuf::from(s)))
    }
}

impl AsRef<Path> for FilePath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ProjectPath(pub PathBuf);

impl ProjectPath {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    pub fn resolve(&self, relative: &FilePath) -> FilePath {
        if relative.is_relative() {
            FilePath(self.0.join(&relative.0))
        } else {
            relative.clone()
        }
    }
}

impl fmt::Display for ProjectPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.display())
    }
}

impl AsRef<Path> for ProjectPath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FileContent {
    pub text: String,
    pub line_count: usize,
    pub byte_count: usize,
}

impl FileContent {
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let line_count = text.lines().count();
        let byte_count = text.len();
        Self {
            text,
            line_count,
            byte_count,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.text.lines()
    }

    pub fn get_line(&self, line_number: usize) -> Option<&str> {
        self.text.lines().nth(line_number)
    }
}

impl From<String> for FileContent {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}

impl From<&str> for FileContent {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

impl fmt::Display for FileContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct TokenCount(pub usize);

impl TokenCount {
    pub fn zero() -> Self {
        Self(0)
    }

    pub fn new(count: usize) -> Self {
        Self(count)
    }

    pub fn as_usize(&self) -> usize {
        self.0
    }

    pub fn is_zero(&self) -> bool {
        self.0 == 0
    }

    pub fn saturating_sub(self, other: TokenCount) -> TokenCount {
        TokenCount(self.0.saturating_sub(other.0))
    }

    pub fn saturating_add(self, other: TokenCount) -> TokenCount {
        TokenCount(self.0.saturating_add(other.0))
    }
}

impl fmt::Display for TokenCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} tokens", self.0)
    }
}

impl From<usize> for TokenCount {
    fn from(n: usize) -> Self {
        Self(n)
    }
}

impl From<TokenCount> for usize {
    fn from(t: TokenCount) -> usize {
        t.0
    }
}

impl std::ops::Add for TokenCount {
    type Output = TokenCount;

    fn add(self, rhs: TokenCount) -> TokenCount {
        TokenCount(self.0.saturating_add(rhs.0))
    }
}

impl std::ops::Sub for TokenCount {
    type Output = TokenCount;

    fn sub(self, rhs: TokenCount) -> TokenCount {
        TokenCount(self.0.saturating_sub(rhs.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_path() {
        let path = FilePath::new("src/main.rs");
        assert_eq!(path.extension(), Some("rs"));
        assert_eq!(path.file_name(), Some("main.rs"));
        assert!(path.is_relative());
    }

    #[test]
    fn test_project_path_resolve() {
        let project = ProjectPath::new("/home/user/project");
        let file = FilePath::new("src/main.rs");
        let resolved = project.resolve(&file);
        assert_eq!(resolved.0, PathBuf::from("/home/user/project/src/main.rs"));
    }

    #[test]
    fn test_file_content() {
        let content = FileContent::new("line1\nline2\nline3");
        assert_eq!(content.line_count, 3);
        assert_eq!(content.get_line(0), Some("line1"));
        assert_eq!(content.get_line(2), Some("line3"));
    }

    #[test]
    fn test_token_count() {
        let a = TokenCount::new(100);
        let b = TokenCount::new(50);
        assert_eq!(a + b, TokenCount::new(150));
        assert_eq!(a - b, TokenCount::new(50));
        assert_eq!(b - a, TokenCount::new(0)); // saturating
    }
}
