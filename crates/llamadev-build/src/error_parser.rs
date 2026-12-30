pub struct BuildErrorParser;

impl BuildErrorParser {
    pub fn parse_errors(&self, output: &str) -> Vec<BuildError> {
        let _ = output;
        Vec::new()
    }
}

pub struct BuildError {
    pub file_path: String,
    pub line: u32,
    pub message: String,
}
