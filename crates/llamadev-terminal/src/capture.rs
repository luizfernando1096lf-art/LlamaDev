pub struct OutputCapture;

impl Default for OutputCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputCapture {
    pub fn new() -> Self {
        Self
    }

    pub fn capture_line(&self, line: &str) {
        let _ = line;
    }

    pub fn get_output(&self) -> String {
        String::new()
    }
}
