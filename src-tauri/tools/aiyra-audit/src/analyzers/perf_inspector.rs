use crate::analyzers::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use std::fs;
use syn::visit::Visit;

pub struct PerformanceInspector;

impl Analyzer for PerformanceInspector {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut score: u32 = 100;
        let mut violations = Vec::new();

        for file in &graph.files {
            if let Ok(content) = fs::read_to_string(&file.path) {
                if let Ok(ast) = syn::parse_file(&content) {
                    let mut visitor = PerfVisitor {
                        file_path: file.path.clone(),
                        violations: Vec::new(),
                        in_async: false,
                    };
                    visitor.visit_file(&ast);

                    let penalty = (visitor.violations.len() as u32) * 10;
                    score = score.saturating_sub(penalty);
                    violations.extend(visitor.violations);
                }

                // Check for text-based blocking Mutex::lock
                let mut pos = 0;
                while let Some(idx) = content[pos..].find(".lock()") {
                    let actual_idx = pos + idx;
                    let remainder = &content[actual_idx + 7..];
                    if !remainder.trim_start().starts_with(".await") {
                        violations.push(format!("{}: Blocking Mutex::lock() found", file.path));
                        score = score.saturating_sub(10);
                    }
                    pos = actual_idx + 7;
                }
            }
        }

        AnalyzerResult { score, violations }
    }
}

struct PerfVisitor {
    file_path: String,
    violations: Vec<String>,
    in_async: bool,
}

impl<'ast> Visit<'ast> for PerfVisitor {
    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        let prev_async = self.in_async;
        self.in_async = i.sig.asyncness.is_some();
        syn::visit::visit_item_fn(self, i);
        self.in_async = prev_async;
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        let prev_async = self.in_async;
        self.in_async = i.sig.asyncness.is_some();
        syn::visit::visit_impl_item_fn(self, i);
        self.in_async = prev_async;
    }

    fn visit_expr_call(&mut self, i: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*i.func {
            let path_str = p
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");
            if path_str == "std::thread::sleep" {
                self.violations.push(format!(
                    "{}: Synchronous std::thread::sleep found",
                    self.file_path
                ));
            }
        }
        syn::visit::visit_expr_call(self, i);
    }

    fn visit_expr_loop(&mut self, i: &'ast syn::ExprLoop) {
        if self.in_async {
            let mut await_finder = AwaitFinder { found: false };
            await_finder.visit_expr_loop(i);
            if !await_finder.found {
                self.violations.push(format!(
                    "{}: Tight loop without yield in async context",
                    self.file_path
                ));
            }
        }
        syn::visit::visit_expr_loop(self, i);
    }

    fn visit_expr_while(&mut self, i: &'ast syn::ExprWhile) {
        if self.in_async {
            let mut await_finder = AwaitFinder { found: false };
            await_finder.visit_expr_while(i);
            if !await_finder.found {
                self.violations.push(format!(
                    "{}: Tight loop without yield in async context",
                    self.file_path
                ));
            }
        }
        syn::visit::visit_expr_while(self, i);
    }
}

struct AwaitFinder {
    found: bool,
}

impl<'ast> Visit<'ast> for AwaitFinder {
    fn visit_expr_await(&mut self, _i: &'ast syn::ExprAwait) {
        self.found = true;
    }

    fn visit_expr_yield(&mut self, _i: &'ast syn::ExprYield) {
        self.found = true;
    }

    fn visit_macro(&mut self, i: &'ast syn::Macro) {
        if let Some(segment) = i.path.segments.last() {
            if segment.ident == "yield_now" {
                self.found = true;
            }
        }
        syn::visit::visit_macro(self, i);
    }
}
