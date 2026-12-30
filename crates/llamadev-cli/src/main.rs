use llamadev_common::debug::{DebugSink, StdoutDebugSink};
use llamadev_common::traits::PromptMode;
use llamadev_connector::client::ConnectorConfig;
use llamadev_orchestrator::{Orchestrator, OrchestratorConfig, OrchestratorRequest};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

fn print_usage() {
    eprintln!("Usage: llamadev --task <TASK> [OPTIONS]");
    eprintln!();
    eprintln!("Options:");
    eprintln!("  --task <TEXT>        Task description (required)");
    eprintln!("  --workspace <PATH>   Project directory (default: current dir)");
    eprintln!("  --host <HOST>        LLM server host (default: localhost)");
    eprintln!("  --port <PORT>        LLM server port (default: 8080)");
    eprintln!("  --model <MODEL>      Model identifier (default: default)");
    eprintln!("  --timeout <SECS>     LLM request timeout in seconds (default: 120)");
    eprintln!("  --build-cmd <CMD>    Build command to run after patching");
    eprintln!("  --mock               Use mock LLM response (no server needed)");
    eprintln!("  --debug              Enable debug mode (JSON timeline output)");
    eprintln!("  --help               Show this help");
}

fn mock_response(task: &str, _workspace: &std::path::Path) -> String {
    let lower = task.to_lowercase();

    if lower.contains("executar build")
        || lower.contains("execute build")
        || lower.contains("run build")
        || lower.contains("compile")
        || lower.contains("compilar")
    {
        return "The project is already correct. No code changes needed.".to_string();
    }

    // Detect file creation requests (match words, not exact phrases)
    let words: Vec<&str> = lower.split_whitespace().collect();
    let is_create = words
        .iter()
        .any(|w| *w == "criar" || *w == "crie" || *w == "cria" || *w == "create")
        && words.iter().any(|w| {
            *w == "arquivo" || *w == "arquivos" || *w == "pasta" || *w == "file" || *w == "files"
        });

    let raw_filename = task
        .split_whitespace()
        .find(|w| {
            w.contains('.')
                && (w.ends_with(".cs")
                    || w.ends_with(".rs")
                    || w.ends_with(".py")
                    || w.ends_with(".js")
                    || w.ends_with(".txt")
                    || w.ends_with(".json")
                    || w.ends_with(".md")
                    || w.ends_with(".xml")
                    || w.ends_with(".csproj"))
        })
        .map(|s| s.to_string())
        .or_else(|| {
            let exts = [
                ".cs", ".rs", ".py", ".js", ".txt", ".json", ".md", ".xml", ".csproj",
            ];
            let bare_ext = words.iter().find(|w| {
                exts.iter().any(|e| {
                    let ext = e.trim_start_matches('.');
                    w.len() == ext.len() && w.eq_ignore_ascii_case(ext)
                })
            });
            if let Some(ext) = bare_ext {
                return Some(format!("output.{}", ext));
            }
            None
        })
        .unwrap_or_else(|| "output.txt".to_string());
    // Sanitize filename: reject traversal, absolute, control chars
    let filename = {
        let p = std::path::Path::new(&raw_filename);
        if raw_filename.contains("..")
            || p.is_absolute()
            || raw_filename
                .chars()
                .any(|c| c.is_control() || c == '/' || c == '\\' || c == ':')
        {
            "output.txt".to_string()
        } else {
            // Also strip any directory components, keep only file name
            p.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("output.txt")
                .to_string()
        }
    };

    if is_create {
        let sanitized_task = task
            .replace("```", "'''")
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect::<String>();
        let content = if lower.contains("data de hoje")
            || lower.contains("today")
            || lower.contains("current date")
            || lower.contains("data atual")
        {
            format!("{}\n", chrono::Utc::now().format("%Y-%m-%d"))
        } else if lower.contains("hello world") || lower.contains("ola mundo") {
            "Hello, World!\n".to_string()
        } else {
            format!("Created by LlamaDev Agent\nTask: {}\n", sanitized_task)
        };

        // Emit one `+` line per content line; a malformed hunk would be rejected by the parser.
        let body = content.trim_end_matches('\n');
        let lines: Vec<&str> = if body.is_empty() {
            vec![""]
        } else {
            body.lines().collect()
        };
        let mut patch = format!(
            "```patch\n--- /dev/null\n+++ b/{}\n@@ -0,0 +1,{} @@\n",
            filename,
            lines.len()
        );
        for line in lines {
            patch.push('+');
            patch.push_str(line);
            patch.push('\n');
        }
        patch.push_str("```");
        return patch;
    }

    // Detect modification requests
    if lower.contains("modifique")
        || lower.contains("modify")
        || lower.contains("edite")
        || lower.contains("edit")
        || lower.contains("change")
        || lower.contains("adicione")
        || lower.contains("add")
    {
        // Find an existing code file in the workspace to modify
        if let Ok(entries) = std::fs::read_dir(_workspace) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    if ext == "cs" || ext == "rs" || ext == "py" || ext == "js" {
                        let fname = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        // Read actual file content to generate valid patch
                        if let Ok(content) = std::fs::read_to_string(&path)
                            && let Some(first_line) = content.lines().next()
                        {
                            // Hunk replaces the first line only: old=1, new=1.
                            return format!(
                                "```patch\n--- a/{}\n+++ b/{}\n@@ -1,1 +1,1 @@\n-{}\n+{}\n```",
                                fname, fname, first_line, "Hello, World!"
                            );
                        }
                        return format!(
                            "```patch\n--- a/{}\n+++ b/{}\n@@ -0,0 +1 @@\n+Hello, World!\n```",
                            fname, fname
                        );
                    }
                }
            }
        }
        // Fallback if no code files found
        return "No files to modify in workspace.".to_string();
    }

    // Default: acknowledge task — sanitize to avoid patch injection
    let safe_task = task
        .replace("```", "'''")
        .replace('"', "'")
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect::<String>();
    format!(
        "I understand the task: \"{}\". No code changes needed.",
        safe_task
    )
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || args.contains(&"--help".to_string()) {
        print_usage();
        return;
    }

    let mut task = None;
    let mut workspace = None;
    let mut host = None;
    let mut port = None;
    let mut model = None;
    let mut timeout = None;
    let mut build_cmd = None;
    let mut mock = false;
    let mut debug = false;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].clone();
        // Fetch the value for an option and fail fast when it is missing or another flag.
        let mut take_value = |flag: &str| -> String {
            match args.get(i + 1) {
                Some(v) if !v.starts_with("--") => {
                    i += 1;
                    v.clone()
                }
                _ => {
                    eprintln!("Missing value for {}", flag);
                    print_usage();
                    std::process::exit(1);
                }
            }
        };
        match arg.as_str() {
            "--task" => task = Some(take_value("--task")),
            "--workspace" => workspace = Some(PathBuf::from(take_value("--workspace"))),
            "--host" => host = Some(take_value("--host")),
            "--port" => port = Some(take_value("--port")),
            "--model" => model = Some(take_value("--model")),
            "--timeout" => {
                let s = take_value("--timeout");
                match s.parse::<u64>() {
                    Ok(v) => timeout = Some(v),
                    Err(_) => {
                        eprintln!("Invalid --timeout value: {}", s);
                        std::process::exit(1);
                    }
                }
            }
            "--build-cmd" => build_cmd = Some(take_value("--build-cmd")),
            "--mock" => mock = true,
            "--debug" => debug = true,
            other => {
                eprintln!("Unknown argument: {}", other);
                print_usage();
                std::process::exit(1);
            }
        }
        i += 1;
    }

    let task = match task {
        Some(t) => t,
        None => {
            eprintln!("Error: --task is required");
            print_usage();
            std::process::exit(1);
        }
    };

    // Validate host/port if provided
    if let Some(ref h) = host {
        if h.is_empty()
            || h.len() > 253
            || !h
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
        {
            eprintln!("Invalid --host value: {}", h);
            std::process::exit(1);
        }
        if h.contains("..") || h.starts_with('-') || h.starts_with('.') {
            eprintln!("Invalid --host value: {}", h);
            std::process::exit(1);
        }
    }
    if let Some(ref p) = port {
        match p.parse::<u16>() {
            Ok(v) if v >= 1 => {}
            _ => {
                eprintln!("Invalid --port value: {} (must be 1-65535)", p);
                std::process::exit(1);
            }
        }
    }

    let workspace_path =
        workspace.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    println!("=== LlamaDev Agent ===");
    println!();
    println!("Task:     {}", task);
    println!("Workspace: {}", workspace_path.display());
    println!("Mock:     {}", mock);
    if let Some(ref cmd) = build_cmd {
        println!("Build:    {}", cmd);
    }
    println!();
    println!(
        "Server:   http://{}:{} (model: {})",
        host.as_deref().unwrap_or("localhost"),
        port.as_deref().unwrap_or("8080"),
        model.as_deref().unwrap_or("default")
    );
    println!();

    let mock_response = if mock {
        let resp = mock_response(&task, &workspace_path);
        println!("--- Mock LLM Response ---");
        println!("{}", resp);
        println!("--- End Mock Response ---");
        println!();
        Some(resp)
    } else {
        None
    };

    let config = OrchestratorConfig {
        connector_config: ConnectorConfig {
            base_url: match (&host, &port) {
                (Some(h), Some(p)) => format!("http://{}:{}", h, p),
                (Some(h), None) => format!("http://{}", h),
                (None, Some(p)) => format!("http://localhost:{}", p),
                (None, None) => "http://localhost:8080".to_string(),
            },
            model: model.clone().unwrap_or_else(|| "default".to_string()),
            timeout_secs: timeout.unwrap_or(120),
        },
        max_context_tokens: 8000,
        build_command: build_cmd.clone(),
        mode: PromptMode::Code,
        mock_response,
        permission_log_path: None,
        debug_enabled: debug,
    };

    let pipeline_start = Instant::now();
    let orchestrator = if debug {
        let sink: Arc<dyn DebugSink> = Arc::new(StdoutDebugSink::new(pipeline_start));
        Orchestrator::with_debug_sink(config, sink)
    } else {
        Orchestrator::new(config)
    };
    let request = OrchestratorRequest {
        message: task.clone(),
        workspace_path: workspace_path.clone(),
    };

    println!("Running orchestrator (8-step pipeline)...");
    println!();

    match orchestrator.execute(request).await {
        Ok(result) => {
            println!("=== Orchestrator Result ===");
            println!();
            println!("Task ID:  {}", result.task.id);
            println!("Steps:    {}", result.steps.len());
            println!("Success:  {}", result.success);
            println!();

            for step in &result.steps {
                let status = if step.success { "OK" } else { "FAIL" };
                println!(
                    "  [{}] {} — {}ms — {}",
                    status,
                    step.name,
                    step.duration.as_millis(),
                    step.details
                );
            }

            if !result.patches_applied.is_empty() {
                println!();
                println!("=== Patches Applied ===");
                for r in &result.patches_applied {
                    let status = if r.success { "OK" } else { "FAIL" };
                    println!(
                        "  [{}] {} -> {:?} {}",
                        status,
                        r.file_path,
                        r.operation,
                        r.error.as_deref().unwrap_or("")
                    );
                }
            }

            if let Some(ref build) = result.build {
                println!();
                println!("=== Build Result ===");
                println!("Exit code: {}", build.exit_code);
                if !build.stdout.trim().is_empty() {
                    println!("stdout:");
                    for line in build.stdout.lines() {
                        println!("  {}", line);
                    }
                }
                if !build.stderr.trim().is_empty() {
                    println!("stderr:");
                    for line in build.stderr.lines() {
                        println!("  {}", line);
                    }
                }
                if build.exit_code == 0 {
                    println!();
                    println!("Build SUCCEEDED");
                } else {
                    println!();
                    println!("Build FAILED (exit code {})", build.exit_code);
                }
            }

            println!();
            println!("Total time: {}ms", result.total_duration.as_millis());
            println!();
            println!("=== Agent Complete ===");
        }
        Err(e) => {
            eprintln!("Orchestrator error: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_create_multiline_patch_is_well_formed() {
        let resp = mock_response(
            "create a file notes.txt with today's date",
            std::path::Path::new("."),
        );
        let parsed = llamadev_patch::parser::PatchParser::parse(&resp);
        assert_eq!(parsed.len(), 1, "expected one parsed patch, got: {resp}");
        assert_eq!(parsed[0].file_path, "notes.txt");
        assert!(
            parsed[0].content.contains("Created by LlamaDev Agent")
                || parsed[0].content.contains('-')
        );
        assert!(!parsed[0].content.contains("```"));
    }

    #[test]
    fn mock_modify_patch_has_consistent_hunk_header() {
        let dir = std::env::temp_dir().join(format!("llamadev_cli_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("app.rs"),
            "fn main() {\n    println!(\"hi\");\n}\n",
        )
        .unwrap();
        let resp = mock_response("modify app.rs", &dir);
        let parsed = llamadev_patch::parser::PatchParser::parse(&resp);
        assert_eq!(parsed.len(), 1, "expected one parsed patch, got: {resp}");
        assert_eq!(parsed[0].file_path, "app.rs");
        let hunk = &parsed[0].hunks[0];
        assert_eq!(hunk.old_count, 1);
        assert_eq!(hunk.new_count, 1);
        assert_eq!(hunk.removed.len(), 1);
        assert_eq!(hunk.added.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
