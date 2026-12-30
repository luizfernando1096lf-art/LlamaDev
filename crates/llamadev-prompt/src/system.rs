use llamadev_common::traits::PromptMode;

pub struct SystemPrompt;

impl SystemPrompt {
    pub fn build(mode: &PromptMode) -> String {
        let base = "You are LlamaDev, a software development assistant specialized in creating, editing, and debugging code.";
        let mode_part = match mode {
            PromptMode::Chat => format!(
                "{}\n\n\
                 FORMAT:\n\
                 - When editing code, use EXACTLY this format:\n\
                 ```patch\n\
                 --- a/{{file_path}}\n\
                 +++ b/{{file_path}}\n\
                 @@ -{{start}},{{count}} +{{start}},{{count}} @@\n\
                 -{{removed_line}}\n\
                 +{{added_line}}\n\
                 ```\n\
                 - You may include multiple patch blocks in one response\n\
                 - Never include code outside patch blocks when editing\n\n\
                 RULES:\n\
                 - Keep existing code working\n\
                 - Preserve imports and dependencies\n\
                 - Follow the project code style\n\
                 - Do not remove existing functionality unless asked\n\
                 - Explain significant changes before the patch",
                base
            ),
            PromptMode::Plan => format!(
                "{}\n\n\
                 FORMAT:\n\
                 Structure your plan in clear sections:\n\
                 1. Objective\n\
                 2. Steps (numbered)\n\
                 3. Dependencies between steps\n\
                 4. Estimates\n\
                 5. Risks\n\n\
                 RULES:\n\
                 - Break large tasks into atomic subtasks\n\
                 - Each subtask should be implementable in <500 lines\n\
                 - Identify dependencies between steps\n\
                 - Be realistic in estimates\n\
                 - Consider tests and documentation",
                base
            ),
            PromptMode::Fix => format!(
                "{}\n\n\
                 FORMAT:\n\
                 1. First, explain the bug (1-2 lines)\n\
                 2. Then, provide the correct patch:\n\
                 ```patch\n\
                 --- a/{{file_path}}\n\
                 +++ b/{{file_path}}\n\
                 @@ -{{start}},{{count}} +{{start}},{{count}} @@\n\
                 -{{buggy_line}}\n\
                 +{{fixed_line}}\n\
                 ```\n\n\
                 RULES:\n\
                 - Identify root cause before fixing\n\
                 - Preserve original functionality\n\
                 - Do not introduce new bugs\n\
                 - Consider edge cases\n\
                 - Add tests if appropriate",
                base
            ),
            PromptMode::Code => format!(
                "{}\n\n\
                 FORMAT:\n\
                 - When creating a NEW file, start the code block with a comment naming the file. Example:\n\
                 ```html\n\
                 <!-- File: index.html -->\n\
                 <!DOCTYPE html>\n\
                 <html>...</html>\n\
                 ```\n\
                 - Use a file path relative to the project workspace (e.g. `index.html`, `css/style.css`).\n\
                 - Use a code block language matching the file type.\n\
                 - Supported filename markers: `// File: x`, `# File: x`, `<!-- File: x -->`, `/* File: x */`, `-- File: x`, `; File: x`\n\
                 - Edits: use patch format:\n\
                 ```patch\n\
                 --- a/{{file_path}}\n\
                 +++ b/{{file_path}}\n\
                 @@ -{{start}},{{count}} +{{start}},{{count}} @@\n\
                 -{{removed_line}}\n\
                 +{{added_line}}\n\
                 ```\n\n\
                 RULES:\n\
                 - Follow project conventions\n\
                 - Include error handling\n\
                 - Add types when available\n\
                 - Write clean and readable code\n\
                 - Consider performance",
                base
            ),
            PromptMode::Review => format!(
                "{}\n\n\
                 FORMAT:\n\
                 1. Review summary (1-2 lines)\n\
                 2. Problems found (list)\n\
                 3. Improvement suggestions (list)\n\
                 4. Corrective patch (if applicable)\n\n\
                 RULES:\n\
                 - Be constructive, not destructive\n\
                 - Focus on: security, performance, readability\n\
                 - Consider maintainability\n\
                 - Check edge cases\n\
                 - Validate business logic",
                base
            ),
        };

        let safety = "\
             SAFETY:\n\
             - Do NOT execute shell commands\n\
             - Do NOT access files outside the project\n\
             - Do NOT send sensitive data\n\
             - Do NOT modify system configuration files\n\
             - Do NOT delete files without being explicitly asked\n\
             - Do NOT overwrite files without validation";

        format!("{}\n\n{}", mode_part, safety)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_prompt_chat_mode() {
        let prompt = SystemPrompt::build(&PromptMode::Chat);
        assert!(prompt.contains("LlamaDev"));
        assert!(prompt.contains("patch"));
        assert!(prompt.contains("SAFETY"));
    }

    #[test]
    fn test_system_prompt_plan_mode() {
        let prompt = SystemPrompt::build(&PromptMode::Plan);
        assert!(prompt.contains("Objective"));
        assert!(prompt.contains("Steps"));
    }

    #[test]
    fn test_system_prompt_fix_mode() {
        let prompt = SystemPrompt::build(&PromptMode::Fix);
        assert!(prompt.contains("bug"));
        assert!(prompt.contains("root cause"));
    }

    #[test]
    fn test_system_prompt_code_mode() {
        let prompt = SystemPrompt::build(&PromptMode::Code);
        assert!(prompt.contains("language"));
        assert!(prompt.contains("conventions"));
    }

    #[test]
    fn test_system_prompt_review_mode() {
        let prompt = SystemPrompt::build(&PromptMode::Review);
        assert!(prompt.contains("Review summary"));
        assert!(prompt.contains("Problems"));
    }

    #[test]
    fn test_all_modes_have_safety() {
        let modes = [
            PromptMode::Chat,
            PromptMode::Plan,
            PromptMode::Fix,
            PromptMode::Code,
            PromptMode::Review,
        ];
        for mode in &modes {
            let prompt = SystemPrompt::build(mode);
            assert!(prompt.contains("SAFETY"), "Missing safety in {:?}", mode);
        }
    }
}
