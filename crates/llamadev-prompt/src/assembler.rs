pub struct PromptAssembler;

fn sanitize_delimiters(s: &str) -> String {
    s.replace("===", "==\u{200B}=")
        .replace("###", "#\u{200B}##")
}

fn sanitize_path(p: &str) -> String {
    // Remove control chars and limit length
    p.chars().filter(|c| !c.is_control()).take(256).collect()
}

impl PromptAssembler {
    pub fn assemble(
        system: &str,
        context_files: &[(String, String)],
        history: &[(String, String)],
        user_message: &str,
    ) -> String {
        let mut parts = Vec::new();

        parts.push("### REGRAS ###".to_string());
        parts.push(sanitize_delimiters(system));

        if !context_files.is_empty() {
            parts.push("### CONTEXTO ###".to_string());
            for (path, content) in context_files {
                let safe_path = sanitize_path(path);
                let safe_content = sanitize_delimiters(content);
                parts.push(format!(
                    "=== {} ===\n{}\n=== FIM {} ===",
                    safe_path, safe_content, safe_path
                ));
            }
        }

        if !history.is_empty() {
            parts.push("### HISTÓRICO ###".to_string());
            for (role, msg) in history {
                let safe_role = sanitize_delimiters(role);
                let safe_msg = sanitize_delimiters(msg);
                // Validate role is known, otherwise prefix with UNKNOWN
                let role_tag = match safe_role.as_str() {
                    "User" | "Assistant" | "System" => safe_role,
                    _ => format!("UNKNOWN({})", safe_role),
                };
                parts.push(format!("{}: {}", role_tag, safe_msg));
            }
        }

        parts.push("### TAREFA ###".to_string());
        parts.push(sanitize_delimiters(user_message));

        parts.join("\n\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assemble_minimal() {
        let result = PromptAssembler::assemble("system msg", &[], &[], "user msg");
        assert!(result.contains("### REGRAS ###"));
        assert!(result.contains("system msg"));
        assert!(result.contains("### TAREFA ###"));
        assert!(result.contains("user msg"));
        assert!(!result.contains("### CONTEXTO ###"));
        assert!(!result.contains("### HISTÓRICO ###"));
    }

    #[test]
    fn test_assemble_with_context() {
        let files = vec![("src/main.rs".to_string(), "fn main() {}".to_string())];
        let result = PromptAssembler::assemble("sys", &files, &[], "task");
        assert!(result.contains("### CONTEXTO ###"));
        assert!(result.contains("=== src/main.rs ==="));
        assert!(result.contains("fn main() {}"));
        assert!(result.contains("=== FIM src/main.rs ==="));
    }

    #[test]
    fn test_assemble_with_history() {
        let history = vec![
            ("User".to_string(), "Hello".to_string()),
            ("Assistant".to_string(), "Hi".to_string()),
        ];
        let result = PromptAssembler::assemble("sys", &[], &history, "task");
        assert!(result.contains("### HISTÓRICO ###"));
        assert!(result.contains("User: Hello"));
        assert!(result.contains("Assistant: Hi"));
    }

    #[test]
    fn test_assemble_full() {
        let files = vec![("a.rs".to_string(), "code".to_string())];
        let history = vec![("User".to_string(), "msg".to_string())];
        let result = PromptAssembler::assemble("sys", &files, &history, "task");
        assert!(result.contains("### REGRAS ###"));
        assert!(result.contains("### CONTEXTO ###"));
        assert!(result.contains("### HISTÓRICO ###"));
        assert!(result.contains("### TAREFA ###"));
    }

    #[test]
    fn test_section_order() {
        let result = PromptAssembler::assemble("sys", &[], &[], "task");
        let rules_pos = result.find("### REGRAS ###").unwrap();
        let task_pos = result.find("### TAREFA ###").unwrap();
        assert!(rules_pos < task_pos);
    }
}
