pub struct AstParser;

impl AstParser {
    pub fn parse(&self, source: &str, language: &str) -> anyhow::Result<Vec<AstNode>> {
        let _ = (source, language);
        Ok(Vec::new())
    }
}

pub struct AstNode {
    pub kind: String,
    pub start_line: u32,
    pub end_line: u32,
}
