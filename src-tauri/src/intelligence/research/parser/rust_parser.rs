use super::{Diagnostic, DiagnosticLevel, LanguageParser, ParseResult, ParserConfig};
use crate::intelligence::research::semantic::models::SourceLocation;
use crate::intelligence::research::semantic::models::{EntityType, SemanticEntity, Visibility};
use crate::runtime::object::id::{ObjectType, UniversalID};
use std::collections::HashMap;
use syn::spanned::Spanned;
use syn::visit::Visit;

pub struct RustParser;

impl Default for RustParser {
    fn default() -> Self {
        Self::new()
    }
}

impl RustParser {
    pub fn new() -> Self {
        Self
    }
}

struct SynVisitor<'a> {
    entities: &'a mut Vec<SemanticEntity>,
    file_path: String,
    module_path: Vec<String>,
    current_impl: Option<String>,
}

impl<'a, 'ast> Visit<'ast> for SynVisitor<'a> {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        let name = node.ident.to_string();
        self.module_path.push(name.clone());

        let full_name = self.module_path.join("::");
        self.entities.push(SemanticEntity {
            id: UniversalID::new(ObjectType::KnowledgeNode),
            name: full_name.clone(),
            entity_type: EntityType::Module,
            version: 1,
            visibility: get_visibility(&node.vis),
            location: get_location(node.span(), &self.file_path),
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });

        syn::visit::visit_item_mod(self, node);
        self.module_path.pop();
    }

    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        self.entities.push(SemanticEntity {
            id: UniversalID::new(ObjectType::KnowledgeNode),
            name: "import".to_string(), // placeholder for now
            entity_type: EntityType::Import,
            version: 1,
            visibility: get_visibility(&node.vis),
            location: get_location(node.span(), &self.file_path),
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });
        syn::visit::visit_item_use(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        let name = node.ident.to_string();
        let mut path = self.module_path.clone();
        path.push(name.clone());
        let full_name = path.join("::");

        self.entities.push(SemanticEntity {
            id: UniversalID::new(ObjectType::KnowledgeNode),
            name: full_name,
            entity_type: EntityType::Struct,
            version: 1,
            visibility: get_visibility(&node.vis),
            location: get_location(node.span(), &self.file_path),
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });

        syn::visit::visit_item_struct(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        let ty_name = if let syn::Type::Path(type_path) = &*node.self_ty {
            type_path
                .path
                .segments
                .last()
                .map(|segment| segment.ident.to_string())
        } else {
            None
        };

        let prev = self.current_impl.clone();
        self.current_impl = ty_name;

        syn::visit::visit_item_impl(self, node);

        self.current_impl = prev;
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let name = node.sig.ident.to_string();
        let mut path = self.module_path.clone();

        let mut metadata = HashMap::new();
        if let Some(impl_name) = &self.current_impl {
            path.push(impl_name.clone());
            metadata.insert(
                "impl_for".to_string(),
                serde_json::Value::String(impl_name.clone()),
            );
        }

        path.push(name.clone());
        let full_name = path.join("::");

        let is_test = node.attrs.iter().any(|attr| {
            attr.path().is_ident("test")
                || attr.path().segments.last().map(|s| s.ident.to_string())
                    == Some("test".to_string())
        });

        let entity_type = if is_test {
            EntityType::Test
        } else if self.current_impl.is_some() {
            EntityType::Method
        } else {
            EntityType::Function
        };

        self.entities.push(SemanticEntity {
            id: UniversalID::new(ObjectType::KnowledgeNode),
            name: full_name,
            entity_type,
            version: 1,
            visibility: get_visibility(&node.vis),
            location: get_location(node.span(), &self.file_path),
            metadata,
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });

        syn::visit::visit_item_fn(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        let name = node.ident.to_string();
        let mut path = self.module_path.clone();
        path.push(name.clone());
        let full_name = path.join("::");

        self.entities.push(SemanticEntity {
            id: UniversalID::new(ObjectType::KnowledgeNode),
            name: full_name,
            entity_type: EntityType::Enum,
            version: 1,
            visibility: get_visibility(&node.vis),
            location: get_location(node.span(), &self.file_path),
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });
        syn::visit::visit_item_enum(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        let name = node.ident.to_string();
        let mut path = self.module_path.clone();
        path.push(name.clone());
        let full_name = path.join("::");

        self.entities.push(SemanticEntity {
            id: UniversalID::new(ObjectType::KnowledgeNode),
            name: full_name,
            entity_type: EntityType::Trait,
            version: 1,
            visibility: get_visibility(&node.vis),
            location: get_location(node.span(), &self.file_path),
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });
        syn::visit::visit_item_trait(self, node);
    }

    fn visit_item_macro(&mut self, node: &'ast syn::ItemMacro) {
        let name = if let Some(ident) = &node.ident {
            ident.to_string()
        } else {
            "macro_invocation".to_string()
        };
        let mut path = self.module_path.clone();
        path.push(name.clone());
        let full_name = path.join("::");

        self.entities.push(SemanticEntity {
            id: UniversalID::new(ObjectType::KnowledgeNode),
            name: full_name,
            entity_type: EntityType::Macro,
            version: 1,
            visibility: Visibility::Unknown,
            location: get_location(node.span(), &self.file_path),
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });
        syn::visit::visit_item_macro(self, node);
    }
}

fn get_visibility(vis: &syn::Visibility) -> Visibility {
    match vis {
        syn::Visibility::Public(_) => Visibility::Public,
        syn::Visibility::Restricted(_) => Visibility::Protected,
        syn::Visibility::Inherited => Visibility::Private,
    }
}

fn get_location(span: proc_macro2::Span, file_path: &str) -> SourceLocation {
    let start = span.start();
    let end = span.end();
    SourceLocation {
        file_path: file_path.to_string(),
        start_line: start.line,
        start_col: start.column,
        end_line: end.line,
        end_col: end.column,
    }
}

impl LanguageParser for RustParser {
    fn parse(&self, bytes: &[u8], config: &ParserConfig) -> Result<ParseResult, String> {
        let code = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;

        let mut diagnostics = Vec::new();
        let mut entities = Vec::new();

        match syn::parse_file(code) {
            Ok(file_ast) => {
                let mut visitor = SynVisitor {
                    entities: &mut entities,
                    file_path: config.file_path.clone(),
                    module_path: Vec::new(),
                    current_impl: None,
                };
                visitor.visit_file(&file_ast);
            }
            Err(e) => {
                diagnostics.push(Diagnostic {
                    level: DiagnosticLevel::Error,
                    message: e.to_string(),
                    line: 0,
                    column: 0,
                });
            }
        };

        let mut metadata = HashMap::new();
        metadata.insert("parser".to_string(), "syn".to_string());
        metadata.insert("file_path".to_string(), config.file_path.clone());

        Ok(ParseResult {
            entities,
            diagnostics,
            language: "rust".to_string(),
            parser_version: "2.0".to_string(),
            metadata,
        })
    }
}
