#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedPatch {
    pub file_path: String,
    pub operation: PatchOperation,
    pub content: String,
    pub language: Option<String>,
    pub hunks: Vec<Hunk>,
}

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchOperation {
    Create,
    Modify,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub removed: Vec<String>,
    pub added: Vec<String>,
    pub removed_offsets: Vec<usize>,
    pub context_lines: Vec<(usize, String)>,
}

pub struct PatchParser;

#[derive(Debug, Clone, Copy)]
pub struct ParseOptions {
    /// When false, code blocks without an explicit `File:` marker are ignored
    /// instead of becoming implicit `Create` patches (prompt-injection guard).
    pub allow_implicit_create: bool,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            allow_implicit_create: true,
        }
    }
}

impl PatchParser {
    pub fn parse(response: &str) -> Vec<ParsedPatch> {
        Self::parse_with_options(response, ParseOptions::default())
    }

    pub fn parse_with_options(response: &str, options: ParseOptions) -> Vec<ParsedPatch> {
        let mut patches = Vec::new();
        let blocks = extract_code_blocks(response);

        for block in &blocks {
            if let Some(patch) = parse_patch_block(block) {
                patches.push(patch);
            } else if let Some(patch) = parse_new_file_block(block, options.allow_implicit_create) {
                patches.push(patch);
            }
        }

        patches
    }
}

fn is_safe_filename(name: &str) -> bool {
    use std::path::Component;

    if name.is_empty() {
        return false;
    }
    let name = name.trim();
    if name.is_empty() {
        return false;
    }
    if name.contains('\\') || name.contains('\0') {
        return false;
    }
    let path = Path::new(name);
    if path.is_absolute() {
        return false;
    }
    for component in path.components() {
        if matches!(component, Component::ParentDir | Component::Prefix(_)) {
            return false;
        }
    }
    true
}

fn strip_comment_prefix(s: &str) -> Option<&str> {
    for prefix in ["//", "/*", "*", "#", "--", ";", "%", "<!--"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return Some(rest);
        }
    }
    None
}

fn extract_filename_marker(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let stripped = strip_comment_prefix(trimmed).unwrap_or(trimmed).trim();

    let name = stripped
        .strip_prefix("File:")
        .map(str::trim)
        .map(|s| s.trim_end_matches("*/").trim_end_matches("-->").trim())
        .map(|s| s.trim_matches('"').trim_matches('`').trim())
        .filter(|s| is_safe_filename(s))?;

    Some(name.to_string())
}

fn default_filename_for_language(lang: &str) -> Option<String> {
    let lang = lang.to_ascii_lowercase();
    let name = match lang.as_str() {
        "html" | "htm" => "index.html",
        "css" => "style.css",
        "js" | "javascript" | "jsx" => "script.js",
        "ts" | "typescript" | "tsx" => "script.ts",
        "python" | "py" => "main.py",
        "rust" | "rs" => "main.rs",
        "c" => "main.c",
        "cpp" | "cc" | "c++" => "main.cpp",
        "csharp" | "cs" => "Program.cs",
        "java" => "Main.java",
        "go" => "main.go",
        "json" => "data.json",
        "md" | "markdown" => "README.md",
        "yaml" | "yml" => "config.yaml",
        "toml" => "config.toml",
        "sh" | "bash" => "script.sh",
        "sql" => "script.sql",
        "txt" => "output.txt",
        "xml" => "config.xml",
        "csv" => "data.csv",
        "php" => "index.php",
        "rb" | "ruby" => "main.rb",
        "vue" => "App.vue",
        "svelte" => "App.svelte",
        "kt" | "kotlin" => "Main.kt",
        "dart" => "main.dart",
        "dockerfile" => "Dockerfile",
        _ => return None,
    };
    Some(name.to_string())
}

struct CodeBlock {
    language: Option<String>,
    content: String,
}

fn extract_code_blocks(text: &str) -> Vec<CodeBlock> {
    const MAX_BLOCKS: usize = 32;
    const MAX_TEXT: usize = 1024 * 1024;
    let mut blocks = Vec::new();
    let text = if text.len() > MAX_TEXT {
        // Never split a multi-byte UTF-8 character at the truncation boundary.
        let mut end = MAX_TEXT;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        &text[..end]
    } else {
        text
    };
    let mut remaining = text;

    loop {
        if blocks.len() >= MAX_BLOCKS {
            break;
        }
        let fence_start = match remaining.find("```") {
            Some(pos) => pos,
            None => break,
        };

        let after_fence = remaining.get(fence_start + 3..).unwrap_or("");
        let lang_end = after_fence.find('\n').unwrap_or(after_fence.len());
        let language = after_fence.get(..lang_end).unwrap_or("").trim().to_string();
        let language = if language.is_empty() {
            None
        } else {
            Some(language)
        };

        let content_start = after_fence.get(lang_end..).unwrap_or("");
        let content_start = content_start.strip_prefix('\n').unwrap_or(content_start);

        let close_fence = match content_start.find("```") {
            Some(pos) => pos,
            None => break,
        };

        let content = content_start
            .get(..close_fence)
            .unwrap_or("")
            .trim_end()
            .to_string();
        blocks.push(CodeBlock { language, content });

        let skip_to = fence_start
            .checked_add(3)
            .and_then(|v| v.checked_add(lang_end))
            .and_then(|v| v.checked_add(1))
            .and_then(|v| v.checked_add(close_fence))
            .and_then(|v| v.checked_add(3));
        let skip_to = match skip_to {
            Some(v) if v <= remaining.len() => v,
            _ => break,
        };
        remaining = &remaining[skip_to..];
    }

    blocks
}

fn parse_patch_block(block: &CodeBlock) -> Option<ParsedPatch> {
    let lang = block.language.as_deref().unwrap_or("");
    if lang != "patch" && lang != "diff" {
        return None;
    }

    let mut old_path = None;
    let mut new_path = None;
    let mut is_new_file = false;
    let mut hunks = Vec::new();
    let mut removed = Vec::new();
    let mut added = Vec::new();
    let mut removed_offsets = Vec::new();
    let mut context_lines = Vec::new();
    let mut context_offset = 0usize;
    let mut current_old_start = 0;
    let mut current_old_count = 0;
    let mut current_new_start = 0;
    let mut current_new_count = 0;
    let mut in_hunk = false;

    for line in block.content.lines() {
        if line.strip_prefix("--- ").is_some() && line.contains("/dev/null") {
            is_new_file = true;
        } else if let Some(path) = line.strip_prefix("--- a/") {
            let path = path.trim().to_string();
            if !path.is_empty() {
                old_path = Some(path);
            }
        } else if let Some(path) = line.strip_prefix("+++ b/") {
            let path = path.trim().to_string();
            if !path.is_empty() {
                new_path = Some(path);
            }
        } else if let Some(hunk_header) = line.strip_prefix("@@ ") {
            if in_hunk && (!removed.is_empty() || !added.is_empty()) {
                hunks.push(Hunk {
                    old_start: current_old_start,
                    old_count: current_old_count,
                    new_start: current_new_start,
                    new_count: current_new_count,
                    removed: removed.clone(),
                    added: added.clone(),
                    removed_offsets: removed_offsets.clone(),
                    context_lines: context_lines.clone(),
                });
                removed.clear();
                added.clear();
                removed_offsets.clear();
                context_lines.clear();
            }
            context_offset = 0;

            if let Some((old_range, _rest)) = hunk_header.split_once(" @@")
                && let Some((old_part, new_part)) = old_range.split_once(' ')
            {
                let old_nums: Vec<&str> = old_part.trim_start_matches('-').split(',').collect();
                let new_nums: Vec<&str> = new_part.trim_start_matches('+').split(',').collect();

                current_old_start = old_nums.first().and_then(|s| s.parse().ok()).unwrap_or(0);
                current_old_count = old_nums.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
                current_new_start = new_nums.first().and_then(|s| s.parse().ok()).unwrap_or(0);
                current_new_count = new_nums.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            }
            in_hunk = true;
        } else if in_hunk {
            if line.starts_with('-') && !line.starts_with("---") {
                removed_offsets.push(context_offset);
                removed.push(line[1..].to_string());
                context_offset += 1;
            } else if line.starts_with('+') && !line.starts_with("+++") {
                added.push(line[1..].to_string());
            } else if let Some(rest) = line.strip_prefix(' ') {
                context_lines.push((context_offset, rest.to_string()));
                context_offset += 1;
            } else if !line.is_empty() {
                context_offset += 1;
            }
        }
    }

    if in_hunk && (!removed.is_empty() || !added.is_empty()) {
        hunks.push(Hunk {
            old_start: current_old_start,
            old_count: current_old_count,
            new_start: current_new_start,
            new_count: current_new_count,
            removed,
            added,
            removed_offsets,
            context_lines,
        });
    }

    let file_path = match (old_path, new_path) {
        (_, Some(p)) => p,
        (Some(p), None) => p,
        (None, None) => return None,
    };

    if hunks.is_empty() {
        return None;
    }

    let operation = if is_new_file {
        PatchOperation::Create
    } else {
        PatchOperation::Modify
    };

    let content = if is_new_file {
        let all_added: Vec<&str> = hunks
            .iter()
            .flat_map(|h| h.added.iter().map(|s| s.as_str()))
            .collect();
        all_added.join("\n")
    } else {
        block.content.clone()
    };

    Some(ParsedPatch {
        file_path,
        operation,
        content,
        language: block.language.clone(),
        hunks,
    })
}

fn parse_new_file_block(block: &CodeBlock, allow_implicit_create: bool) -> Option<ParsedPatch> {
    let lang = block.language.as_deref()?;
    if lang == "patch" || lang == "diff" || lang.is_empty() {
        return None;
    }
    if block.content.trim().is_empty() {
        return None;
    }

    let first_line = block.content.lines().next().unwrap_or("");

    let (file_path, content) = match extract_filename_marker(first_line) {
        Some(name) => {
            let content = block
                .content
                .lines()
                .enumerate()
                .filter(|(i, _)| *i != 0)
                .map(|(_, l)| l)
                .collect::<Vec<_>>()
                .join("\n");
            (name, content)
        }
        None => {
            if !allow_implicit_create {
                return None;
            }
            let name = default_filename_for_language(lang)?;
            (name, block.content.clone())
        }
    };

    let content = content.trim().to_string();
    if content.is_empty() {
        return None;
    }

    Some(ParsedPatch {
        file_path,
        operation: PatchOperation::Create,
        content,
        language: block.language.clone(),
        hunks: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty() {
        let patches = PatchParser::parse("No code here");
        assert_eq!(patches.len(), 0);
    }

    #[test]
    fn test_parse_patch_block() {
        let response = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("hello");
+    println!("world");
 }
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].file_path, "src/main.rs");
        assert_eq!(patches[0].operation, PatchOperation::Modify);
        assert_eq!(patches[0].hunks.len(), 1);
        assert_eq!(
            patches[0].hunks[0].removed,
            vec!["    println!(\"hello\");"]
        );
        assert_eq!(patches[0].hunks[0].added, vec!["    println!(\"world\");"]);
    }

    #[test]
    fn test_parse_new_file() {
        let response = r#"```rust
fn main() {
    println!("new file");
}
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].operation, PatchOperation::Create);
        assert!(patches[0].content.contains("fn main()"));
        assert_eq!(patches[0].language, Some("rust".to_string()));
    }

    #[test]
    fn test_parse_multiple_patches() {
        let response = r#"```patch
--- a/src/a.rs
+++ b/src/a.rs
@@ -1,2 +1,2 @@
-fn a() {}
+fn a() { println!("updated"); }
```

```patch
--- a/src/b.rs
+++ b/src/b.rs
@@ -1,2 +1,2 @@
-fn b() {}
+fn b() { println!("updated too"); }
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 2);
        assert_eq!(patches[0].file_path, "src/a.rs");
        assert_eq!(patches[1].file_path, "src/b.rs");
    }

    #[test]
    fn test_parse_multiple_hunks() {
        let response = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("hello");
+    println!("world");
 }
@@ -10,3 +10,3 @@
 fn helper() {
-    return 1;
+    return 2;
 }
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].hunks.len(), 2);
    }

    #[test]
    fn test_parse_patch_without_header() {
        let response = r#"```patch
-fn old() {}
+fn new() {}
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 0);
    }

    #[test]
    fn test_parse_new_file_empty_content() {
        let response = r#"```rust
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 0);
    }

    #[test]
    fn test_parse_patch_with_only_additions() {
        let response = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
 fn main() {
+    let x = 1;
     println!("hello");
 }
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].hunks[0].removed, Vec::<String>::new());
        assert_eq!(patches[0].hunks[0].added, vec!["    let x = 1;"]);
    }

    #[test]
    fn test_parse_patch_with_only_deletions() {
        let response = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,4 +1,3 @@
 fn main() {
-    let x = 1;
     println!("hello");
 }
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].hunks[0].removed, vec!["    let x = 1;"]);
        assert_eq!(patches[0].hunks[0].added, Vec::<String>::new());
    }

    #[test]
    fn test_parse_ignores_non_code_blocks() {
        let response = r#"Some text

```python
print("hello")
```

More text"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].operation, PatchOperation::Create);
        assert_eq!(patches[0].language, Some("python".to_string()));
    }

    #[test]
    fn test_parse_mixed_patch_and_code() {
        let response = r#"Here is the fix:

```patch
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,2 +1,2 @@
-fn broken() {}
+fn fixed() {}
```

And here is a new helper:

```rust
fn helper() -> i32 { 42 }
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 2);
        assert_eq!(patches[0].operation, PatchOperation::Modify);
        assert_eq!(patches[0].file_path, "src/lib.rs");
        assert_eq!(patches[1].operation, PatchOperation::Create);
    }

    #[test]
    fn test_parse_new_file_via_dev_null() {
        let response = r#"```patch
--- /dev/null
+++ b/Hello.cs
@@ -0,0 +1,5 @@
+namespace HelloApp
+{
+    public class Hello
+    {
+    }
+}
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].operation, PatchOperation::Create);
        assert_eq!(patches[0].file_path, "Hello.cs");
        assert!(patches[0].content.contains("namespace HelloApp"));
        assert_eq!(patches[0].hunks[0].added.len(), 6);
    }

    #[test]
    fn test_parse_new_file_with_filename_marker() {
        let response = r#"```html
<!-- File: index.html -->
<!DOCTYPE html>
<html><body>hi</body></html>
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].operation, PatchOperation::Create);
        assert_eq!(patches[0].file_path, "index.html");
        assert!(!patches[0].content.contains("File:"));
        assert!(patches[0].content.contains("<!DOCTYPE html>"));
    }

    #[test]
    fn test_parse_new_file_with_hash_marker() {
        let response = r#"```python
# File: main.py
print("hello")
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].file_path, "main.py");
        assert_eq!(patches[0].content, "print(\"hello\")");
    }

    #[test]
    fn test_parse_new_file_with_slash_marker_subdir() {
        let response = r#"```css
/* File: css/style.css */
body { margin: 0; }
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].file_path, "css/style.css");
        assert!(patches[0].content.contains("body"));
    }

    #[test]
    fn test_parse_new_file_fallback_by_language() {
        let response = r#"```html
<!DOCTYPE html>
<html><body>fallback</body></html>
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].operation, PatchOperation::Create);
        assert_eq!(patches[0].file_path, "index.html");
        assert!(patches[0].content.contains("<!DOCTYPE html>"));
    }

    #[test]
    fn test_parse_new_file_unknown_language_no_marker() {
        let response = r#"```foobar
some content
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 0);
    }

    #[test]
    fn test_parse_new_file_unsafe_marker_falls_back_safe() {
        let response = r#"```html
<!-- File: C:\evil\index.html -->
<!DOCTYPE html>
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].file_path, "index.html");
        assert!(patches[0].content.contains("<!DOCTYPE html>"));
    }

    #[test]
    fn test_parse_new_file_traversal_marker_falls_back_safe() {
        let response = r#"```html
<!-- File: ../index.html -->
<!DOCTYPE html>
```"#;

        let patches = PatchParser::parse(response);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].file_path, "index.html");
    }

    #[test]
    fn test_strict_mode_rejects_implicit_create() {
        let response = "```python\nprint(\"hi\")\n```";
        let strict = ParseOptions {
            allow_implicit_create: false,
        };
        let patches = PatchParser::parse_with_options(response, strict);
        assert_eq!(patches.len(), 0);

        // Explicit marker still accepted in strict mode
        let marked = "```python\n# File: hello.py\nprint(\"hi\")\n```";
        let patches = PatchParser::parse_with_options(marked, strict);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].file_path, "hello.py");
    }
}
