pub struct UniversalGraph {
    pub nodes: Vec<String>,
    pub edges: Vec<(String, String)>,
    pub files: Vec<crate::parser::ast::ParsedFile>,
}

impl UniversalGraph {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            files: Vec::new(),
        }
    }
}
