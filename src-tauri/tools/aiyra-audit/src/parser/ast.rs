use crate::graph::UniversalGraph;
use std::path::Path;
use syn::visit::Visit;
use walkdir::WalkDir;

pub struct ParsedFile {
    pub path: String,
    pub structs_found: Vec<String>,
    pub enums_found: Vec<String>,
    pub traits_found: Vec<String>,
    pub impls_found: Vec<String>,
    pub incomplete_markers: usize, // todo! or unimplemented!
}

pub fn parse_directory(dir_path: &Path) -> anyhow::Result<Vec<ParsedFile>> {
    let mut graph = UniversalGraph::new();
    let mut parsed_files = Vec::new();

    for entry in WalkDir::new(dir_path).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let content = std::fs::read_to_string(path)?;
            let ast = syn::parse_file(&content)?;

            let mut visitor = FileVisitor::new();
            visitor.visit_file(&ast);

            for s in &visitor.structs {
                graph.nodes.push(format!("Struct: {}", s));
            }
            for e in &visitor.enums {
                graph.nodes.push(format!("Enum: {}", e));
            }
            for t in &visitor.traits {
                graph.nodes.push(format!("Trait: {}", t));
            }
            for i in &visitor.impls {
                graph.nodes.push(format!("Impl: {}", i));
            }

            parsed_files.push(ParsedFile {
                path: path.to_string_lossy().to_string(),
                structs_found: visitor.structs,
                enums_found: visitor.enums,
                traits_found: visitor.traits,
                impls_found: visitor.impls,
                incomplete_markers: visitor.todos,
            });
        }
    }

    Ok(parsed_files)
}

struct FileVisitor {
    structs: Vec<String>,
    enums: Vec<String>,
    traits: Vec<String>,
    impls: Vec<String>,
    todos: usize,
}

impl FileVisitor {
    fn new() -> Self {
        Self {
            structs: Vec::new(),
            enums: Vec::new(),
            traits: Vec::new(),
            impls: Vec::new(),
            todos: 0,
        }
    }
}

impl<'ast> Visit<'ast> for FileVisitor {
    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        self.structs.push(i.ident.to_string());
        syn::visit::visit_item_struct(self, i);
    }

    fn visit_item_enum(&mut self, i: &'ast syn::ItemEnum) {
        self.enums.push(i.ident.to_string());
        syn::visit::visit_item_enum(self, i);
    }

    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) {
        self.traits.push(i.ident.to_string());
        syn::visit::visit_item_trait(self, i);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if let syn::Type::Path(p) = &*i.self_ty {
            if let Some(segment) = p.path.segments.last() {
                self.impls.push(segment.ident.to_string());
            }
        }
        syn::visit::visit_item_impl(self, i);
    }

    fn visit_macro(&mut self, i: &'ast syn::Macro) {
        if let Some(segment) = i.path.segments.last() {
            if segment.ident == "todo" || segment.ident == "unimplemented" {
                self.todos += 1;
            }
        }
        syn::visit::visit_macro(self, i);
    }
}
