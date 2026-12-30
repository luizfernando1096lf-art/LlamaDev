use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct StreamChunk {
    pub choices: Vec<StreamChoice>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StreamChoice {
    pub delta: Option<StreamDelta>,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StreamDelta {
    pub content: Option<String>,
}

pub struct SseEvent {
    pub data: Option<String>,
}

pub struct SseParser {
    buffer: String,
}

impl Default for SseParser {
    fn default() -> Self {
        Self::new()
    }
}

impl SseParser {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
        }
    }

    pub fn parse_line(&mut self, line: &str) -> Option<SseEvent> {
        if line.is_empty() {
            let event = if !self.buffer.is_empty() {
                Some(SseEvent {
                    data: Some(self.buffer.clone()),
                })
            } else {
                None
            };
            self.buffer.clear();
            return event;
        }

        // Support both "data: " and "data:" (spec allows without space)
        let d = line.strip_prefix("data:")?;
        let data = d.strip_prefix(' ').unwrap_or(d);

        let data = data.trim_end();
        if data == "[DONE]" {
            return Some(SseEvent { data: None });
        }
        // Concatenate multi-line data fields with newline per SSE spec
        if !self.buffer.is_empty() {
            self.buffer.push('\n');
        }
        self.buffer.push_str(data);
        None
    }

    pub fn flush(&mut self) -> Option<SseEvent> {
        if !self.buffer.is_empty() {
            let event = Some(SseEvent {
                data: Some(self.buffer.clone()),
            });
            self.buffer.clear();
            event
        } else {
            None
        }
    }
}

pub struct StreamHandler;

impl StreamHandler {
    pub async fn stream_complete(
        client: &reqwest::Client,
        url: &str,
        model: &str,
        messages: &[(String, String)],
        cancel_rx: &tokio::sync::watch::Receiver<bool>,
    ) -> anyhow::Result<String> {
        let request_body = serde_json::json!({
            "model": model,
            "messages": messages.iter().map(|(role, content)| {
                serde_json::json!({"role": role, "content": content})
            }).collect::<Vec<_>>(),
            "stream": true,
            "temperature": 0.7,
        });

        let response = client
            .post(url)
            .header("Accept", "text/event-stream")
            .json(&request_body)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Stream request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            let truncated: String = body.chars().take(1024).collect();
            anyhow::bail!("HTTP {}: {}", status, truncated);
        }

        let mut sse_parser = SseParser::new();
        let mut accumulated = String::new();
        const MAX_ACCUMULATED: usize = 1024 * 1024; // 1 MiB cap
        const MAX_LEFTOVER: usize = 64 * 1024; // 64 KiB cap for partial UTF-8 buffer

        let mut stream = response.bytes_stream();
        use futures_util::StreamExt;

        let mut current_line = String::new();
        let mut leftover_bytes: Vec<u8> = Vec::new();

        while let Some(chunk_result) = stream.next().await {
            if *cancel_rx.borrow() {
                anyhow::bail!("Stream cancelled");
            }

            let chunk = match chunk_result {
                Ok(c) => c,
                Err(e) => anyhow::bail!("Stream read error: {}", e),
            };

            // Incremental UTF-8 decode handling split multi-byte sequences
            if leftover_bytes.len() + chunk.len() > MAX_LEFTOVER + 4096 {
                anyhow::bail!("Stream byte buffer exceeded cap");
            }
            leftover_bytes.extend_from_slice(&chunk);
            let text = match String::from_utf8(leftover_bytes.clone()) {
                Ok(s) => {
                    leftover_bytes.clear();
                    s
                }
                Err(e) => {
                    let valid_up_to = e.utf8_error().valid_up_to();
                    if valid_up_to == 0 && leftover_bytes.len() < 4 {
                        // Incomplete sequence at end — keep for next chunk
                        continue;
                    }
                    let valid = String::from_utf8_lossy(&leftover_bytes[..valid_up_to]).to_string();
                    let remaining = leftover_bytes[valid_up_to..].to_vec();
                    leftover_bytes = remaining;
                    // If we had an error mid-stream, use lossy for valid part
                    if valid.is_empty() && !leftover_bytes.is_empty() {
                        // Still incomplete, wait for more bytes
                        continue;
                    }
                    valid
                }
            };
            for ch in text.chars() {
                if ch == '\n' {
                    if let Some(event) = sse_parser.parse_line(&current_line) {
                        if let Some(data) = event.data {
                            if let Ok(parsed) = serde_json::from_str::<StreamChunk>(&data)
                                && let Some(choice) = parsed.choices.first()
                                && let Some(delta) = &choice.delta
                                && let Some(content) = &delta.content
                            {
                                if accumulated.len() + content.len() > MAX_ACCUMULATED {
                                    anyhow::bail!(
                                        "Stream accumulated too large (>{} bytes)",
                                        MAX_ACCUMULATED
                                    );
                                }
                                accumulated.push_str(content);
                            }
                        } else {
                            return Ok(accumulated);
                        }
                    }
                    current_line.clear();
                } else if ch != '\r' {
                    current_line.push(ch);
                }
            }
        }

        // Flush any remaining data
        if !current_line.is_empty()
            && let Some(event) = sse_parser.parse_line(&current_line)
            && let Some(data) = event.data
            && let Ok(parsed) = serde_json::from_str::<StreamChunk>(&data)
            && let Some(choice) = parsed.choices.first()
            && let Some(delta) = &choice.delta
            && let Some(content) = &delta.content
            && accumulated.len() + content.len() <= MAX_ACCUMULATED
        {
            accumulated.push_str(content);
        }
        // Also flush parser buffer for streams ending without trailing newline
        if let Some(event) = sse_parser.flush()
            && let Some(data) = event.data
            && let Ok(parsed) = serde_json::from_str::<StreamChunk>(&data)
            && let Some(choice) = parsed.choices.first()
            && let Some(delta) = &choice.delta
            && let Some(content) = &delta.content
            && accumulated.len() + content.len() <= MAX_ACCUMULATED
        {
            accumulated.push_str(content);
        }

        Ok(accumulated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sse_parser_data_line() {
        let mut parser = SseParser::new();
        let event = parser.parse_line("data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}");
        assert!(event.is_none());
        let event = parser.parse_line("");
        assert!(event.is_some());
        let event = event.unwrap();
        assert!(event.data.is_some());
        assert!(event.data.unwrap().contains("Hi"));
    }

    #[test]
    fn test_sse_parser_done() {
        let mut parser = SseParser::new();
        let event = parser.parse_line("data: [DONE]");
        assert!(event.is_some());
        assert!(event.unwrap().data.is_none());
    }

    #[test]
    fn test_sse_parser_empty_line_flushes() {
        let mut parser = SseParser::new();
        parser.parse_line("data: test123");
        let event = parser.parse_line("");
        assert!(event.is_some());
        assert!(event.unwrap().data.unwrap() == "test123");
    }

    #[test]
    fn test_sse_parser_comment_ignored() {
        let mut parser = SseParser::new();
        let event = parser.parse_line(": this is a comment");
        assert!(event.is_none());
    }

    #[test]
    fn test_sse_parser_flush_empty() {
        let mut parser = SseParser::new();
        assert!(parser.flush().is_none());
    }

    #[test]
    fn test_sse_parser_flush_with_data() {
        let mut parser = SseParser::new();
        parser.parse_line("data: remaining");
        let event = parser.flush();
        assert!(event.is_some());
        assert_eq!(event.unwrap().data.unwrap(), "remaining");
    }

    #[test]
    fn test_stream_chunk_deserialize() {
        let json = r#"{"choices":[{"delta":{"content":"Hello"},"finish_reason":null}]}"#;
        let chunk: StreamChunk = serde_json::from_str(json).unwrap();
        assert_eq!(
            chunk.choices[0].delta.as_ref().unwrap().content.as_deref(),
            Some("Hello")
        );
        assert!(chunk.choices[0].finish_reason.is_none());
    }

    #[test]
    fn test_stream_chunk_finish_reason() {
        let json = r#"{"choices":[{"delta":{},"finish_reason":"stop"}]}"#;
        let chunk: StreamChunk = serde_json::from_str(json).unwrap();
        assert_eq!(chunk.choices[0].finish_reason.as_deref(), Some("stop"));
    }
}
