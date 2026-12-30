pub struct FileScore {
    pub path: String,
    pub score: f64,
}

pub trait Scorer: Send + Sync {
    fn score(&self, file_path: &str, task: &str) -> f64;
}
