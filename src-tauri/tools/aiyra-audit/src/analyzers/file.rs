use super::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;

pub struct FileAnalyzer;

impl Analyzer for FileAnalyzer {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let total_files = graph.files.len();
        let mut total_todos = 0;

        for file in &graph.files {
            total_todos += file.incomplete_markers;
        }

        let effective_files = if total_files == 0 { 1 } else { total_files };

        // Deduct points based on the ratio of todos to files
        let ratio = total_todos as f64 / effective_files as f64;
        let penalty = ratio * 20.0; // 20 points penalty per average todo per file

        let score = (100.0 - penalty).clamp(0.0, 100.0) as u32;

        let mut violations = Vec::new();
        if total_todos > 0 {
            violations.push(format!(
                "Found {} todo!/unimplemented! macros across {} files",
                total_todos, total_files
            ));
        }

        AnalyzerResult { score, violations }
    }
}
