pub struct DependencyGraph;

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self
    }

    pub fn add_dependency(&mut self, from: &str, to: &str) {
        let _ = (from, to);
    }

    pub fn get_dependencies(&self, file_path: &str) -> Vec<String> {
        let _ = file_path;
        Vec::new()
    }
}
