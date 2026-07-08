pub mod rust_parser;

use std::collections::HashMap;

/// Result from a Language Parser, containing raw AST or diagnostics.
/// Downstream extractors convert this to Semantic IR.
#[derive(Clone)]
pub struct ParseResult {
    pub entities: Vec<crate::intelligence::research::semantic::models::SemanticEntity>,
    pub diagnostics: Vec<Diagnostic>,
    pub language: String,
    pub parser_version: String,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub enum DiagnosticLevel {
    Error,
    Warning,
    Info,
}

/// A parser configuration
#[derive(Debug, Clone)]
pub struct ParserConfig {
    pub file_path: String,
}

/// The Universal Parser Interface
pub trait LanguageParser: Send + Sync {
    /// Parse source code bytes into a ParseResult
    fn parse(&self, bytes: &[u8], config: &ParserConfig) -> Result<ParseResult, String>;
}
