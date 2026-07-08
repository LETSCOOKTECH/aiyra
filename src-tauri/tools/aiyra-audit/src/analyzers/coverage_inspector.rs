use crate::analyzers::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use syn::visit::Visit;
use syn::{Attribute, ItemFn, ItemMod};

pub struct CoverageInspector;

struct CoverageVisitor {
    has_test_mod: bool,
    test_functions: usize,
}

impl CoverageVisitor {
    fn new() -> Self {
        Self {
            has_test_mod: false,
            test_functions: 0,
        }
    }

    fn is_test_attr(attr: &Attribute) -> bool {
        if attr.meta.path().is_ident("test") {
            return true;
        }
        if attr.meta.path().segments.len() == 2 {
            let segs: Vec<_> = attr.meta.path().segments.iter().collect();
            if segs[0].ident == "tokio" && segs[1].ident == "test" {
                return true;
            }
        }
        false
    }

    fn is_cfg_test(attr: &Attribute) -> bool {
        if let syn::Meta::List(list) = &attr.meta {
            if list.path.is_ident("cfg") {
                if list.tokens.to_string().contains("test") {
                    return true;
                }
            }
        }
        false
    }
}

impl<'ast> Visit<'ast> for CoverageVisitor {
    fn visit_item_mod(&mut self, i: &'ast ItemMod) {
        for attr in &i.attrs {
            if Self::is_cfg_test(attr) {
                self.has_test_mod = true;
            }
        }
        syn::visit::visit_item_mod(self, i);
    }

    fn visit_item_fn(&mut self, i: &'ast ItemFn) {
        for attr in &i.attrs {
            if Self::is_test_attr(attr) {
                self.test_functions += 1;
            }
        }
        syn::visit::visit_item_fn(self, i);
    }
}

impl Analyzer for CoverageInspector {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut violations = Vec::new();
        let mut files_without_tests = 0;
        let total_files = graph.files.len();

        for file in &graph.files {
            if let Ok(content) = std::fs::read_to_string(&file.path) {
                if let Ok(ast) = syn::parse_file(&content) {
                    let mut visitor = CoverageVisitor::new();
                    visitor.visit_file(&ast);

                    if !visitor.has_test_mod && visitor.test_functions == 0 {
                        files_without_tests += 1;
                        violations.push(format!(
                            "File lacks #[cfg(test)] module and test functions: {}",
                            file.path
                        ));
                    }
                }
            }
        }

        let effective_files = if total_files == 0 { 1 } else { total_files };
        let ratio = files_without_tests as f64 / effective_files as f64;
        let penalty = ratio * 100.0;

        let score = (100.0 - penalty).clamp(0.0, 100.0) as u32;

        AnalyzerResult { score, violations }
    }
}
