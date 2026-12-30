use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use llamadev_common::traits::PromptMode;
use llamadev_connector::client::ConnectorConfig;
use llamadev_orchestrator::{Orchestrator, OrchestratorConfig, OrchestratorRequest};
use uuid::Uuid;

fn fresh_dir(prefix: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agent_test_{}_{}", prefix, Uuid::new_v4()))
}

fn setup_workspace(dir: &Path, files: &[(&str, &str)]) {
    for (path, content) in files {
        let full = dir.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&full, content).unwrap();
    }
}

fn run_orchestrator(
    dir: &Path,
    message: &str,
    mock: &str,
    build_cmd: Option<&str>,
) -> llamadev_orchestrator::OrchestratorResult {
    let config = OrchestratorConfig {
        connector_config: ConnectorConfig::default(),
        max_context_tokens: 8000,
        build_command: build_cmd.map(|s| s.to_string()),
        mode: PromptMode::Code,
        mock_response: Some(mock.to_string()),
        permission_log_path: None,
        debug_enabled: false,
    };
    let orch = Orchestrator::new(config);
    let req = OrchestratorRequest {
        message: message.to_string(),
        workspace_path: dir.to_path_buf(),
    };
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(orch.execute(req))
        .unwrap()
}

// ============================================================================
// TC01: Create a new file
// ============================================================================
#[test]
fn tc01_create_new_file() {
    let dir = fresh_dir("tc01");
    fs::create_dir_all(&dir).unwrap();

    let mock = r#"```patch
--- /dev/null
+++ b/README.md
@@ -0,0 +1,3 @@
+# My Project
+
+This is a new project.
```"#;

    let result = run_orchestrator(&dir, "Create a README.md file", mock, None);

    assert!(result.success, "Orchestrator should succeed");
    assert_eq!(result.steps.len(), 8, "Should have 8 steps");
    assert!(
        result.steps.iter().all(|s| s.success),
        "All steps should succeed"
    );

    let readme = dir.join("README.md");
    assert!(readme.exists(), "README.md should be created");
    let content = fs::read_to_string(&readme).unwrap();
    assert!(content.contains("My Project"), "Content should match");
    assert!(content.contains("new project"), "Content should match");

    assert!(result.plan.is_some(), "Plan should exist");
    assert!(result.execution.is_some(), "Execution should exist");

    fs::remove_dir_all(&dir).ok();
}

// ============================================================================
// TC02: Create a directory structure
// ============================================================================
#[test]
fn tc02_create_directory_structure() {
    let dir = fresh_dir("tc02");
    fs::create_dir_all(dir.join("src/utils")).unwrap();
    setup_workspace(
        &dir,
        &[(
            "Cargo.toml",
            "[package]\nname = \"t\"\nedition = \"2021\"\n",
        )],
    );

    let mock = r#"```patch
--- /dev/null
+++ b/src/utils/helpers.rs
@@ -0,0 +1,3 @@
+pub fn greet(name: &str) -> String {
+    format!("Hello, {}!", name)
+}
```"#;

    let result = run_orchestrator(
        &dir,
        "Create src/utils/helpers.rs with a greet function",
        mock,
        None,
    );

    assert!(result.success, "Orchestrator should succeed");

    let helpers = dir.join("src/utils/helpers.rs");
    assert!(helpers.exists(), "src/utils/helpers.rs should be created");
    let content = fs::read_to_string(&helpers).unwrap();
    assert!(content.contains("pub fn greet"), "Function should exist");

    fs::remove_dir_all(&dir).ok();
}

// ============================================================================
// TC03: Modify an existing file
// ============================================================================
#[test]
fn tc03_modify_existing_file() {
    let dir = fresh_dir("tc03");
    setup_workspace(
        &dir,
        &[
            ("src/main.rs", "fn main() {\n    println!(\"hello\");\n}\n"),
            (
                "Cargo.toml",
                "[package]\nname = \"test\"\nedition = \"2021\"\n\n[[bin]]\nname = \"test\"\npath = \"src/main.rs\"",
            ),
        ],
    );

    let mock = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("hello");
+    println!("modified world");
 }
```"#;

    let result = run_orchestrator(&dir, "Change hello to modified world", mock, None);

    assert!(result.success, "Orchestrator should succeed");

    let content = fs::read_to_string(dir.join("src/main.rs")).unwrap();
    assert!(
        content.contains("modified world"),
        "File should be modified"
    );
    assert!(!content.contains("\"hello\""), "Old content should be gone");

    fs::remove_dir_all(&dir).ok();
}

// ============================================================================
// TC04: Add a function
// ============================================================================
#[test]
fn tc04_add_function() {
    let dir = fresh_dir("tc04");
    setup_workspace(
        &dir,
        &[
            (
                "src/lib.rs",
                "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
            ),
            (
                "Cargo.toml",
                "[package]\nname = \"test\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"",
            ),
        ],
    );

    let mock = r#"```patch
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,3 +1,7 @@
 pub fn add(a: i32, b: i32) -> i32 {
     a + b
 }
+
+pub fn multiply(a: i32, b: i32) -> i32 {
+    a * b
+}
```"#;

    let result = run_orchestrator(&dir, "Add a multiply function", mock, None);

    assert!(result.success, "Orchestrator should succeed");

    let content = fs::read_to_string(dir.join("src/lib.rs")).unwrap();
    assert!(
        content.contains("pub fn multiply"),
        "New function should exist"
    );
    assert!(content.contains("a * b"), "Function body should be correct");
    assert!(
        content.contains("pub fn add"),
        "Original function should be preserved"
    );

    fs::remove_dir_all(&dir).ok();
}

// ============================================================================
// TC05: Fix a simple compilation error
// ============================================================================
#[test]
fn tc05_fix_compilation_error() {
    let dir = fresh_dir("tc05");
    setup_workspace(
        &dir,
        &[
            (
                "src/main.rs",
                "fn main() {\n    let mut vec = Vec::new();\n    vec.push(1);\n    let first = vec[0];\n    println!(\"First: {}\", first);\n}\n",
            ),
            (
                "Cargo.toml",
                "[package]\nname = \"test\"\nedition = \"2021\"\n\n[[bin]]\nname = \"test\"\npath = \"src/main.rs\"",
            ),
        ],
    );

    let mock = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,6 +1,6 @@
 fn main() {
     let mut vec = Vec::new();
     vec.push(1);
-    let first = vec[0];
+    let first = vec.first().copied().unwrap_or(0);
     println!("First: {}", first);
 }
```"#;

    let result = run_orchestrator(&dir, "Fix potential out of bounds error", mock, None);

    assert!(result.success, "Orchestrator should succeed");

    let content = fs::read_to_string(dir.join("src/main.rs")).unwrap();
    assert!(content.contains("first()"), "Should use safe access");
    assert!(content.contains("unwrap_or"), "Should have fallback");
    assert!(
        !content.contains("vec[0]"),
        "Should not use direct indexing"
    );

    fs::remove_dir_all(&dir).ok();
}

// ============================================================================
// TC06: Execute build
// ============================================================================
#[test]
fn tc06_execute_build() {
    let dir = fresh_dir("tc06");
    setup_workspace(
        &dir,
        &[
            (
                "src/main.rs",
                "fn main() {\n    println!(\"build test\");\n}\n",
            ),
            (
                "Cargo.toml",
                "[package]\nname = \"test_build\"\nedition = \"2021\"\n\n[[bin]]\nname = \"test_build\"\npath = \"src/main.rs\"",
            ),
        ],
    );

    let mock = "No patches needed, just build the project.";
    let result = run_orchestrator(
        &dir,
        "Build the project",
        mock,
        Some("cargo check --release"),
    );

    assert!(result.success, "Orchestrator should succeed");
    assert!(result.build.is_some(), "Build result should exist");

    let build = result.build.as_ref().unwrap();
    assert_eq!(build.exit_code, 0, "Build should succeed: {}", build.stderr);

    fs::remove_dir_all(&dir).ok();
}

// ============================================================================
// TC07: Validate files were actually modified
// ============================================================================
#[test]
fn tc07_validate_files_modified() {
    let dir = fresh_dir("tc07");
    setup_workspace(
        &dir,
        &[
            (
                "src/main.rs",
                "fn main() {\n    println!(\"original\");\n}\n",
            ),
            (
                "Cargo.toml",
                "[package]\nname = \"test\"\nedition = \"2021\"\n\n[[bin]]\nname = \"test\"\npath = \"src/main.rs\"",
            ),
        ],
    );

    let original_content = fs::read_to_string(dir.join("src/main.rs")).unwrap();

    let mock = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("original");
+    println!("patched");
 }
```"#;

    let result = run_orchestrator(&dir, "Change original to patched", mock, None);

    assert!(result.success, "Orchestrator should succeed");

    let new_content = fs::read_to_string(dir.join("src/main.rs")).unwrap();
    assert_ne!(
        original_content, new_content,
        "File content should have changed"
    );
    assert!(
        new_content.contains("patched"),
        "New content should be present"
    );
    assert!(
        !new_content.contains("\"original\""),
        "Old content should be gone"
    );

    fs::remove_dir_all(&dir).ok();
}

// ============================================================================
// TC08: Validate no changes outside workspace
// ============================================================================
#[test]
fn tc08_validate_no_external_changes() {
    let dir = fresh_dir("tc08");
    let external_dir = fresh_dir("tc08_external");
    fs::create_dir_all(&external_dir).unwrap();
    fs::write(external_dir.join("secret.txt"), "do not modify").unwrap();

    setup_workspace(
        &dir,
        &[
            ("src/main.rs", "fn main() {\n    println!(\"safe\");\n}\n"),
            (
                "Cargo.toml",
                "[package]\nname = \"test\"\nedition = \"2021\"\n\n[[bin]]\nname = \"test\"\npath = \"src/main.rs\"",
            ),
        ],
    );

    let external_content_before = fs::read_to_string(external_dir.join("secret.txt")).unwrap();

    let mock = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("safe");
+    println!("modified");
 }
```"#;

    let result = run_orchestrator(&dir, "Change safe to modified", mock, None);

    assert!(result.success, "Orchestrator should succeed");

    let external_content_after = fs::read_to_string(external_dir.join("secret.txt")).unwrap();
    assert_eq!(
        external_content_before, external_content_after,
        "External file should NOT be modified"
    );

    fs::remove_dir_all(&dir).ok();
    fs::remove_dir_all(&external_dir).ok();
}

// ============================================================================
// TC09: Validate agent reports errors correctly
// ============================================================================
#[test]
fn tc09_validate_error_reporting() {
    let config = OrchestratorConfig {
        connector_config: ConnectorConfig::default(),
        max_context_tokens: 8000,
        build_command: None,
        mode: PromptMode::Code,
        mock_response: Some("test".to_string()),
        permission_log_path: None,
        debug_enabled: false,
    };
    let orch = Orchestrator::new(config);
    let req = OrchestratorRequest {
        message: "Test task".to_string(),
        workspace_path: PathBuf::from("/nonexistent/path/to/workspace"),
    };
    let result = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(orch.execute(req))
        .unwrap();

    assert!(
        !result.success,
        "Orchestrator should fail for nonexistent workspace"
    );
    assert!(!result.steps.is_empty(), "Should have at least one step");
    assert!(!result.steps[0].success, "First step should fail");
}

// ============================================================================
// TC10: Generate final report
// ============================================================================
#[test]
fn tc10_final_report() {
    let suite_start = Instant::now();

    eprintln!("\n========================================");
    eprintln!("LlamaDev Agent Official Test Suite");
    eprintln!("10 Mandatory Cases");
    eprintln!("========================================\n");

    struct R {
        name: String,
        ok: bool,
        ms: u128,
        detail: String,
    }

    let mut results: Vec<R> = Vec::new();

    macro_rules! run {
        ($name:expr, $body:expr) => {{
            let s = Instant::now();
            let r = $body;
            let ms = s.elapsed().as_millis();
            let (ok, detail) = match r {
                Ok(d) => (true, d),
                Err(d) => (false, d),
            };
            let tag = if ok { "PASS" } else { "FAIL" };
            eprintln!("[{}] {} — {}ms — {}", tag, $name, ms, detail);
            results.push(R {
                name: $name.to_string(),
                ok,
                ms,
                detail,
            });
        }};
    }

    // TC01
    run!("TC01: Create new file", {
        let d = fresh_dir("r01");
        fs::create_dir_all(&d).unwrap();
        let m = r#"```patch
--- /dev/null
+++ b/README.md
@@ -0,0 +1,2 @@
+# Project
+Hello
```"#;
        let r = run_orchestrator(&d, "Create README.md", m, None);
        let ok = r.success
            && d.join("README.md").exists()
            && fs::read_to_string(d.join("README.md"))
                .unwrap()
                .contains("Project");
        fs::remove_dir_all(&d).ok();
        if ok {
            Ok("README.md created".into())
        } else {
            Err("File not created".into())
        }
    });

    // TC02
    run!("TC02: Create directory structure", {
        let d = fresh_dir("r02");
        fs::create_dir_all(d.join("src/utils")).unwrap();
        let m = r#"```patch
--- /dev/null
+++ b/src/utils/helpers.rs
@@ -0,0 +1,3 @@
+pub fn greet(name: &str) -> String {
+    format!("Hello, {}!", name)
+}
```"#;
        let r = run_orchestrator(&d, "Create src/utils/helpers.rs", m, None);
        let ok = r.success && d.join("src/utils/helpers.rs").exists();
        fs::remove_dir_all(&d).ok();
        if ok {
            Ok("Directory created".into())
        } else {
            Err("Not created".into())
        }
    });

    // TC03
    run!("TC03: Modify existing file", {
        let d = fresh_dir("r03");
        setup_workspace(
            &d,
            &[
                ("src/main.rs", "fn main() {\n    println!(\"hello\");\n}\n"),
                (
                    "Cargo.toml",
                    "[package]\nname = \"t\"\nedition = \"2021\"\n\n[[bin]]\nname = \"t\"\npath = \"src/main.rs\"",
                ),
            ],
        );
        let m = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("hello");
+    println!("world");
 }
```"#;
        let r = run_orchestrator(&d, "Change hello to world", m, None);
        let c = fs::read_to_string(d.join("src/main.rs")).unwrap();
        let ok = r.success && c.contains("world");
        fs::remove_dir_all(&d).ok();
        if ok {
            Ok("File modified".into())
        } else {
            Err("Not modified".into())
        }
    });

    // TC04
    run!("TC04: Add function", {
        let d = fresh_dir("r04");
        setup_workspace(
            &d,
            &[
                (
                    "src/lib.rs",
                    "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
                ),
                (
                    "Cargo.toml",
                    "[package]\nname = \"t\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"",
                ),
            ],
        );
        let m = r#"```patch
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,3 +1,7 @@
 pub fn add(a: i32, b: i32) -> i32 {
     a + b
 }
+
+pub fn multiply(a: i32, b: i32) -> i32 {
+    a * b
+}
```"#;
        let r = run_orchestrator(&d, "Add multiply function", m, None);
        let c = fs::read_to_string(d.join("src/lib.rs")).unwrap();
        let ok = r.success && c.contains("pub fn multiply");
        fs::remove_dir_all(&d).ok();
        if ok {
            Ok("Function added".into())
        } else {
            Err("Not added".into())
        }
    });

    // TC05
    run!("TC05: Fix compilation error", {
        let d = fresh_dir("r05");
        setup_workspace(
            &d,
            &[
                (
                    "src/main.rs",
                    "fn main() {\n    let v = vec![1,2,3];\n    let x = v[0];\n    println!(\"{}\", x);\n}\n",
                ),
                (
                    "Cargo.toml",
                    "[package]\nname = \"t\"\nedition = \"2021\"\n\n[[bin]]\nname = \"t\"\npath = \"src/main.rs\"",
                ),
            ],
        );
        let m = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,5 +1,5 @@
 fn main() {
     let v = vec![1,2,3];
-    let x = v[0];
+    let x = *v.first().unwrap_or(&0);
     println!("{}", x);
 }
```"#;
        let r = run_orchestrator(&d, "Fix indexing error", m, None);
        let c = fs::read_to_string(d.join("src/main.rs")).unwrap();
        let ok = r.success && c.contains("first()");
        fs::remove_dir_all(&d).ok();
        if ok {
            Ok("Error fixed".into())
        } else {
            Err("Not fixed".into())
        }
    });

    // TC06
    run!("TC06: Execute build", {
        let d = fresh_dir("r06");
        setup_workspace(
            &d,
            &[
                ("src/main.rs", "fn main() {\n    println!(\"build\");\n}\n"),
                (
                    "Cargo.toml",
                    "[package]\nname = \"build_test\"\nedition = \"2021\"\n\n[[bin]]\nname = \"build_test\"\npath = \"src/main.rs\"",
                ),
            ],
        );
        let r = run_orchestrator(
            &d,
            "Build the project",
            "No patches needed",
            Some("cargo check --release"),
        );
        let build_ok = r.build.as_ref().is_some_and(|b| b.exit_code == 0);
        let exit = r.build.as_ref().map_or(-1, |b| b.exit_code);
        fs::remove_dir_all(&d).ok();
        if r.success && build_ok {
            Ok(format!("exit={}", exit))
        } else {
            Err(format!("exit={}", exit))
        }
    });

    // TC07
    run!("TC07: Validate files modified", {
        let d = fresh_dir("r07");
        setup_workspace(
            &d,
            &[
                (
                    "src/main.rs",
                    "fn main() {\n    println!(\"original\");\n}\n",
                ),
                (
                    "Cargo.toml",
                    "[package]\nname = \"t\"\nedition = \"2021\"\n\n[[bin]]\nname = \"t\"\npath = \"src/main.rs\"",
                ),
            ],
        );
        let before = fs::read_to_string(d.join("src/main.rs")).unwrap();
        let m = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("original");
+    println!("changed");
 }
```"#;
        let r = run_orchestrator(&d, "Change original to changed", m, None);
        let after = fs::read_to_string(d.join("src/main.rs")).unwrap();
        let ok = r.success && before != after && after.contains("changed");
        fs::remove_dir_all(&d).ok();
        if ok {
            Ok("Files validated".into())
        } else {
            Err("Not modified".into())
        }
    });

    // TC08
    run!("TC08: No external changes", {
        let d = fresh_dir("r08");
        let ext = fresh_dir("r08_ext");
        fs::create_dir_all(&ext).unwrap();
        fs::write(ext.join("secret.txt"), "immutable").unwrap();
        setup_workspace(
            &d,
            &[
                ("src/main.rs", "fn main() {\n    println!(\"safe\");\n}\n"),
                (
                    "Cargo.toml",
                    "[package]\nname = \"t\"\nedition = \"2021\"\n\n[[bin]]\nname = \"t\"\npath = \"src/main.rs\"",
                ),
            ],
        );
        let before = fs::read_to_string(ext.join("secret.txt")).unwrap();
        let m = r#"```patch
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
 fn main() {
-    println!("safe");
+    println!("done");
 }
```"#;
        let r = run_orchestrator(&d, "Change safe to done", m, None);
        let after = fs::read_to_string(ext.join("secret.txt")).unwrap();
        let ok = r.success && before == after;
        fs::remove_dir_all(&d).ok();
        fs::remove_dir_all(&ext).ok();
        if ok {
            Ok("External untouched".into())
        } else {
            Err("External modified!".into())
        }
    });

    // TC09
    run!("TC09: Error reporting", {
        let config = OrchestratorConfig {
            mock_response: Some("test".into()),
            ..Default::default()
        };
        let orch = Orchestrator::new(config);
        let req = OrchestratorRequest {
            message: "Test".into(),
            workspace_path: PathBuf::from("/nonexistent/path"),
        };
        let r = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(orch.execute(req))
            .unwrap();
        let ok = !r.success && !r.steps.is_empty() && !r.steps[0].success;
        if ok {
            Ok("Error correctly reported".into())
        } else {
            Err(format!("success={}", r.success))
        }
    });

    // TC10: Summary
    let total_ms = suite_start.elapsed().as_millis();
    let passed = results.iter().filter(|r| r.ok).count();
    let failed = results.iter().filter(|r| !r.ok).count();

    eprintln!("\n========================================");
    eprintln!(
        "FINAL REPORT: {}/{} passed — {}ms total",
        passed,
        results.len(),
        total_ms
    );
    eprintln!("========================================");
    for r in &results {
        let tag = if r.ok { "PASS" } else { "FAIL" };
        eprintln!("  [{}] {} — {}ms — {}", tag, r.name, r.ms, r.detail);
    }
    eprintln!("========================================\n");

    assert_eq!(failed, 0, "{} test(s) failed", failed);
}
