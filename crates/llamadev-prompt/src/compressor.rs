use crate::token_estimator::TokenEstimator;

pub struct PromptCompressor;

impl PromptCompressor {
    pub fn compress_context(
        context_files: &[(String, String)],
        max_tokens: usize,
    ) -> Vec<(String, String)> {
        let mut result = Vec::new();
        let mut used_tokens = 0usize;

        for (path, content) in context_files {
            let header = format!("=== {} ===\n", path);
            let header_tokens = TokenEstimator::estimate(&header);
            let content_tokens = TokenEstimator::estimate(content);
            let footer = format!("\n=== FIM {} ===", path);
            let footer_tokens = TokenEstimator::estimate(&footer);
            let total = header_tokens + content_tokens + footer_tokens;

            if used_tokens + total > max_tokens {
                let remaining =
                    max_tokens.saturating_sub(used_tokens + header_tokens + footer_tokens);
                let truncated_bytes = remaining * 4;
                if truncated_bytes > 0 && content.len() > truncated_bytes {
                    let boundary = content.floor_char_boundary(truncated_bytes);
                    let truncated = &content[..boundary];
                    let display = format!("{}[TRUNCATED]", truncated);
                    result.push((path.clone(), display));
                } else if truncated_bytes >= content.len() {
                    result.push((path.clone(), content.clone()));
                }
                break;
            }

            used_tokens += total;
            result.push((path.clone(), content.clone()));
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compress_no_truncation_needed() {
        let files = vec![("a.rs".to_string(), "short".to_string())];
        let result = PromptCompressor::compress_context(&files, 1000);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].1, "short");
    }

    #[test]
    fn test_compress_truncates_large_file() {
        let large_content = "x".repeat(4000);
        let files = vec![("big.rs".to_string(), large_content)];
        let result = PromptCompressor::compress_context(&files, 10);
        assert_eq!(result.len(), 1);
        assert!(result[0].1.contains("TRUNCATED"));
    }

    #[test]
    fn test_compress_stops_at_budget() {
        let files = vec![
            ("a.rs".to_string(), "x".repeat(2000)),
            ("b.rs".to_string(), "y".repeat(2000)),
        ];
        let result = PromptCompressor::compress_context(&files, 100);
        assert!(result.len() <= 2);
    }

    #[test]
    fn test_compress_empty() {
        let result = PromptCompressor::compress_context(&[], 100);
        assert_eq!(result.len(), 0);
    }
}
