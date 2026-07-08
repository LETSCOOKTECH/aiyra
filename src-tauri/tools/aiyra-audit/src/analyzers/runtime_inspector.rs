use crate::analyzers::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use syn::visit::Visit;
use syn::{ImplItem, ItemImpl, Macro};

pub struct RuntimeInspector;

struct RuntimeVisitor {
    violations: Vec<String>,
    penalty: u32,
    file_path: String,
}

impl RuntimeVisitor {
    fn new(file_path: String) -> Self {
        Self {
            violations: Vec::new(),
            penalty: 0,
            file_path,
        }
    }
}

struct HookVisitor {
    has_todo: bool,
    has_unimplemented: bool,
    has_panic: bool,
}

impl<'ast> Visit<'ast> for HookVisitor {
    fn visit_macro(&mut self, mac: &'ast Macro) {
        if let Some(seg) = mac.path.segments.last() {
            let ident = seg.ident.to_string();
            if ident == "todo" || ident == "unimplemented" || ident == "panic" {
                if ident == "todo" {
                    self.has_todo = true;
                } else if ident == "unimplemented" {
                    self.has_unimplemented = true;
                } else if ident == "panic" {
                    self.has_panic = true;
                }
            }
        }
        syn::visit::visit_macro(self, mac);
    }
}

impl<'ast> Visit<'ast> for RuntimeVisitor {
    fn visit_item_impl(&mut self, i: &'ast ItemImpl) {
        if let Some((_, path, _)) = &i.trait_ {
            if let Some(segment) = path.segments.last() {
                let trait_name = segment.ident.to_string();
                if trait_name.contains("Runtime") {
                    let mut has_initialize = false;
                    let mut has_start = false;
                    let mut has_stop = false;

                    let struct_name = if let syn::Type::Path(p) = &*i.self_ty {
                        p.path
                            .segments
                            .last()
                            .map(|s| s.ident.to_string())
                            .unwrap_or_else(|| "Unknown".to_string())
                    } else {
                        "Unknown".to_string()
                    };

                    for item in &i.items {
                        if let ImplItem::Fn(method) = item {
                            let method_name = method.sig.ident.to_string();

                            let mut hook_visitor = HookVisitor {
                                has_todo: false,
                                has_unimplemented: false,
                                has_panic: false,
                            };
                            hook_visitor.visit_impl_item_fn(method);

                            let has_bad_macro = hook_visitor.has_todo
                                || hook_visitor.has_unimplemented
                                || hook_visitor.has_panic;

                            if method_name == "initialize" {
                                has_initialize = true;
                                if has_bad_macro {
                                    self.violations.push(format!(
                                        "Struct '{}' has incomplete 'initialize' hook in {}",
                                        struct_name, self.file_path
                                    ));
                                    self.penalty += 10;
                                }
                            } else if method_name == "start" {
                                has_start = true;
                                if has_bad_macro {
                                    self.violations.push(format!(
                                        "Struct '{}' has incomplete 'start' hook in {}",
                                        struct_name, self.file_path
                                    ));
                                    self.penalty += 10;
                                }
                            } else if method_name == "stop" {
                                has_stop = true;
                                if has_bad_macro {
                                    self.violations.push(format!(
                                        "Struct '{}' has incomplete 'stop' hook in {}",
                                        struct_name, self.file_path
                                    ));
                                    self.penalty += 10;
                                }
                            }
                        }
                    }

                    if !has_initialize {
                        self.violations.push(format!(
                            "Struct '{}' is missing 'initialize' hook in {}",
                            struct_name, self.file_path
                        ));
                        self.penalty += 20;
                    }
                    if !has_start {
                        self.violations.push(format!(
                            "Struct '{}' is missing 'start' hook in {}",
                            struct_name, self.file_path
                        ));
                        self.penalty += 20;
                    }
                    if !has_stop {
                        self.violations.push(format!(
                            "Struct '{}' is missing 'stop' hook in {}",
                            struct_name, self.file_path
                        ));
                        self.penalty += 20;
                    }
                }
            }
        }
        syn::visit::visit_item_impl(self, i);
    }
}

impl Analyzer for RuntimeInspector {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut all_violations = Vec::new();
        let mut total_penalty = 0;

        for file in &graph.files {
            if let Ok(content) = std::fs::read_to_string(&file.path) {
                if let Ok(ast) = syn::parse_file(&content) {
                    let mut visitor = RuntimeVisitor::new(file.path.clone());
                    visitor.visit_file(&ast);

                    for v in visitor.violations {
                        all_violations.push(v);
                    }
                    total_penalty += visitor.penalty;
                }
            }
        }

        let score = (100u32).saturating_sub(total_penalty);

        AnalyzerResult {
            score,
            violations: all_violations,
        }
    }
}
