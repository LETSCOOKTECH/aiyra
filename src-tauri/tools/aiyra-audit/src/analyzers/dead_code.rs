use super::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use std::collections::HashSet;

pub struct DeadCodeAnalyzer;

impl Analyzer for DeadCodeAnalyzer {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut all_impls = HashSet::new();
        for file in &graph.files {
            for imp in &file.impls_found {
                all_impls.insert(imp.clone());
            }
        }

        let mut violations = Vec::new();

        for file in &graph.files {
            for s in &file.structs_found {
                if !all_impls.contains(s) {
                    violations.push(format!(
                        "Struct '{}' is declared in {} but never impl'd",
                        s, file.path
                    ));
                }
            }
            for e in &file.enums_found {
                if !all_impls.contains(e) {
                    violations.push(format!(
                        "Enum '{}' is declared in {} but never impl'd",
                        e, file.path
                    ));
                }
            }
        }

        let penalty = violations.len() as u32 * 5;
        let score = 100u32.saturating_sub(penalty);

        AnalyzerResult { score, violations }
    }
}
