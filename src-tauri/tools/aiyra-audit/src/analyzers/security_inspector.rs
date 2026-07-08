use super::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use syn::visit::Visit;

pub struct SecurityInspector;

impl Analyzer for SecurityInspector {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut score: u32 = 100;
        let mut violations = Vec::new();

        for file in &graph.files {
            let content = match std::fs::read_to_string(&file.path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let ast = match syn::parse_file(&content) {
                Ok(ast) => ast,
                Err(_) => continue,
            };

            let mut visitor = SecurityVisitor {
                unsafe_blocks: 0,
                fs_calls: 0,
            };
            visitor.visit_file(&ast);

            if visitor.unsafe_blocks > 0 {
                let penalty = visitor.unsafe_blocks as u32 * 20; // dramatic reduction
                score = score.saturating_sub(penalty);
                violations.push(format!(
                    "File {} contains {} unsafe block(s).",
                    file.path, visitor.unsafe_blocks
                ));
            }

            if visitor.fs_calls > 0 {
                let penalty = visitor.fs_calls as u32 * 20; // dramatic reduction
                score = score.saturating_sub(penalty);
                violations.push(format!(
                    "File {} contains {} direct fs:: call(s).",
                    file.path, visitor.fs_calls
                ));
            }
        }

        AnalyzerResult { score, violations }
    }
}

struct SecurityVisitor {
    unsafe_blocks: usize,
    fs_calls: usize,
}

impl<'ast> Visit<'ast> for SecurityVisitor {
    fn visit_expr_unsafe(&mut self, i: &'ast syn::ExprUnsafe) {
        self.unsafe_blocks += 1;
        syn::visit::visit_expr_unsafe(self, i);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if i.unsafety.is_some() {
            self.unsafe_blocks += 1;
        }
        syn::visit::visit_item_impl(self, i);
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        if i.sig.unsafety.is_some() {
            self.unsafe_blocks += 1;
        }
        syn::visit::visit_item_fn(self, i);
    }

    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) {
        if i.unsafety.is_some() {
            self.unsafe_blocks += 1;
        }
        syn::visit::visit_item_trait(self, i);
    }

    fn visit_path(&mut self, i: &'ast syn::Path) {
        let segments: Vec<String> = i.segments.iter().map(|s| s.ident.to_string()).collect();
        if segments.len() >= 2 {
            let path_str = segments.join("::");
            if path_str.contains("std::fs")
                || path_str.contains("tokio::fs")
                || path_str.starts_with("fs::")
            {
                self.fs_calls += 1;
            }
        }
        syn::visit::visit_path(self, i);
    }
}
