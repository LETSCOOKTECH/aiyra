use crate::analyzers::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use std::fs;
use syn::visit::Visit;

pub struct CompatibilityInspector;

impl Analyzer for CompatibilityInspector {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut score: u32 = 100;
        let mut violations = Vec::new();

        for file in &graph.files {
            // Assume the compatibility layer is any file with 'compat' or 'sys' in its path
            let is_compat_layer = file.path.contains("compat") || file.path.contains("sys");

            if !is_compat_layer {
                if let Ok(content) = fs::read_to_string(&file.path) {
                    if let Ok(ast) = syn::parse_file(&content) {
                        let mut visitor = CompatVisitor {
                            file_path: file.path.clone(),
                            violations: Vec::new(),
                        };
                        visitor.visit_file(&ast);

                        let penalty = (visitor.violations.len() as u32) * 15;
                        score = score.saturating_sub(penalty);
                        violations.extend(visitor.violations);
                    }
                }
            }
        }

        AnalyzerResult { score, violations }
    }
}

struct CompatVisitor {
    file_path: String,
    violations: Vec<String>,
}

impl<'ast> Visit<'ast> for CompatVisitor {
    fn visit_path(&mut self, i: &'ast syn::Path) {
        let path_str = i
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::");
        if path_str.starts_with("std::os::windows") {
            self.violations.push(format!(
                "{}: Direct use of std::os::windows outside compatibility layer",
                self.file_path
            ));
        } else if path_str.starts_with("std::os::unix") {
            self.violations.push(format!(
                "{}: Direct use of std::os::unix outside compatibility layer",
                self.file_path
            ));
        }
        syn::visit::visit_path(self, i);
    }
}
