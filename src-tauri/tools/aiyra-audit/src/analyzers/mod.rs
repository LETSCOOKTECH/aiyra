use crate::graph::UniversalGraph;

pub mod compat_inspector;
pub mod coverage_inspector;
pub mod dead_code;
pub mod dependency;
pub mod doc_inspector;
pub mod file;
pub mod perf_inspector;
pub mod runtime_inspector;
pub mod security_inspector;

pub struct AnalyzerResult {
    pub score: u32,
    pub violations: Vec<String>,
}

pub trait Analyzer {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult;
}
