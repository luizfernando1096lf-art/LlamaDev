pub struct SymbolIndex;

impl Default for SymbolIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl SymbolIndex {
    pub fn new() -> Self {
        Self
    }

    pub fn add_symbol(&mut self, name: &str, file_path: &str, line: u32) {
        let _ = (name, file_path, line);
    }

    pub fn find_symbol(&self, name: &str) -> Option<Vec<String>> {
        let _ = name;
        None
    }
}
