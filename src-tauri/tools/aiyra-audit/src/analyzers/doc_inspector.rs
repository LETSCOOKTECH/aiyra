use super::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use syn::visit::Visit;

pub struct DocumentationInspector;

impl Analyzer for DocumentationInspector {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut total_public = 0;
        let mut total_documented = 0;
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

            let mut visitor = DocVisitor {
                public_count: 0,
                doc_count: 0,
                undocumented: Vec::new(),
            };
            visitor.visit_file(&ast);

            total_public += visitor.public_count;
            total_documented += visitor.doc_count;

            for item in visitor.undocumented {
                violations.push(format!(
                    "File {} has undocumented public item: {}",
                    file.path, item
                ));
            }
        }

        let mut score: u32 = 100;
        if total_public > 0 {
            let ratio = total_documented as f64 / total_public as f64;
            if ratio < 0.8 {
                let penalty = ((0.8 - ratio) * 100.0) as u32;
                score = score.saturating_sub(penalty);
                violations.push(format!(
                    "Documentation ratio is {:.1}% (below 80%). Penalty applied.",
                    ratio * 100.0
                ));
            }
        }

        AnalyzerResult { score, violations }
    }
}

struct DocVisitor {
    public_count: usize,
    doc_count: usize,
    undocumented: Vec<String>,
}

fn has_doc_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident("doc"))
}

impl<'ast> Visit<'ast> for DocVisitor {
    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        if matches!(i.vis, syn::Visibility::Public(_)) {
            self.public_count += 1;
            if has_doc_attr(&i.attrs) {
                self.doc_count += 1;
            } else {
                self.undocumented.push(format!("Struct '{}'", i.ident));
            }
        }
        syn::visit::visit_item_struct(self, i);
    }

    fn visit_item_enum(&mut self, i: &'ast syn::ItemEnum) {
        if matches!(i.vis, syn::Visibility::Public(_)) {
            self.public_count += 1;
            if has_doc_attr(&i.attrs) {
                self.doc_count += 1;
            } else {
                self.undocumented.push(format!("Enum '{}'", i.ident));
            }
        }
        syn::visit::visit_item_enum(self, i);
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        if matches!(i.vis, syn::Visibility::Public(_)) {
            self.public_count += 1;
            if has_doc_attr(&i.attrs) {
                self.doc_count += 1;
            } else {
                self.undocumented
                    .push(format!("Function '{}'", i.sig.ident));
            }
        }
        syn::visit::visit_item_fn(self, i);
    }
}
