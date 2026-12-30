pub trait Truncator: Send + Sync {
    fn truncate(&self, content: &str, max_tokens: usize) -> String;
}
