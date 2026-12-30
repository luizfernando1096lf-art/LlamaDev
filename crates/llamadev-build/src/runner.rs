use std::process::Stdio;
use tokio::process::Command;

#[derive(Debug, Clone)]
pub struct BuildRequest {
    pub command: String,
    pub args: Vec<String>,
    pub working_directory: Option<String>,
}

#[derive(Debug)]
pub struct BuildResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub struct BuildRunner;

impl BuildRunner {
    pub async fn run(request: &BuildRequest) -> Result<BuildResult, std::io::Error> {
        // Validate working_directory does not contain traversal
        if let Some(ref dir) = request.working_directory {
            let p = std::path::Path::new(dir);
            for comp in p.components() {
                if let std::path::Component::ParentDir = comp {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("working_directory '{}' contains '..' and is rejected", dir),
                    ));
                }
            }
            if dir.chars().any(|c| c.is_control()) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "working_directory contains control characters",
                ));
            }
            // Must exist, be a dir, and not be a symlink (jail guard)
            let meta = std::fs::symlink_metadata(dir).map_err(|e| {
                std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("working_directory '{}' not accessible: {}", dir, e),
                )
            })?;
            if meta.file_type().is_symlink() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "working_directory is a symlink, refusing",
                ));
            }
            if !meta.is_dir() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "working_directory is not a directory",
                ));
            }
        }

        // Validate command not empty and not containing shell metachars
        if request.command.trim().is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "command is empty",
            ));
        }
        if request
            .command
            .contains([';', '&', '|', '`', '$', '\n', '\r'])
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "command contains shell metacharacters and is rejected",
            ));
        }

        let mut cmd = Command::new(&request.command);
        cmd.args(&request.args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        if let Some(ref dir) = request.working_directory {
            cmd.current_dir(dir);
        }

        // Timeout 120s default with output cap 5 MiB
        let output = tokio::time::timeout(std::time::Duration::from_secs(120), cmd.output())
            .await
            .map_err(|_| {
                std::io::Error::new(std::io::ErrorKind::TimedOut, "build timed out after 120s")
            })??;

        const MAX_OUTPUT: usize = 5 * 1024 * 1024;
        let mut stdout = output.stdout;
        let mut stderr = output.stderr;
        if stdout.len() > MAX_OUTPUT {
            stdout.truncate(MAX_OUTPUT);
        }
        if stderr.len() > MAX_OUTPUT {
            stderr.truncate(MAX_OUTPUT);
        }

        Ok(BuildResult {
            exit_code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&stdout).to_string(),
            stderr: String::from_utf8_lossy(&stderr).to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_run_echo() {
        let result = BuildRunner::run(&BuildRequest {
            command: "cmd".to_string(),
            args: vec!["/C".to_string(), "echo hello".to_string()],
            working_directory: None,
        })
        .await
        .unwrap();

        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.contains("hello"));
    }

    #[tokio::test]
    async fn test_run_nonexistent_command() {
        let result = BuildRunner::run(&BuildRequest {
            command: "nonexistent_command_xyz".to_string(),
            args: vec![],
            working_directory: None,
        })
        .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_exit_code_nonzero() {
        let result = BuildRunner::run(&BuildRequest {
            command: "cmd".to_string(),
            args: vec!["/C".to_string(), "exit 42".to_string()],
            working_directory: None,
        })
        .await
        .unwrap();

        assert_eq!(result.exit_code, 42);
    }

    #[tokio::test]
    async fn test_captures_stderr() {
        let result = BuildRunner::run(&BuildRequest {
            command: "cmd".to_string(),
            args: vec!["/C".to_string(), "echo error_line>&2".to_string()],
            working_directory: None,
        })
        .await
        .unwrap();

        assert_eq!(result.exit_code, 0);
        assert!(result.stderr.contains("error_line"));
    }

    #[tokio::test]
    async fn test_working_directory() {
        let result = BuildRunner::run(&BuildRequest {
            command: "cmd".to_string(),
            args: vec!["/C".to_string(), "cd".to_string()],
            working_directory: Some(std::env::temp_dir().to_str().unwrap().to_string()),
        })
        .await
        .unwrap();

        assert_eq!(result.exit_code, 0);
        let out = result.stdout.trim().to_lowercase();
        assert!(out.contains("temp") || out.contains("tmp"));
    }
}
