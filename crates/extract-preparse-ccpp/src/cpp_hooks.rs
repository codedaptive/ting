//! C++'s names, receivers, scopes, method classification and misparse drops (c-cpp.ts `cppExtractor` at 4fdda779).

use super::c_include_import::c_include_import;
use super::declarations::c_type_alias_kind;
use super::qualified_names::cpp_specialized_function_name;
use super::cpp_written_class_parts::cpp_written_class_parts;
use super::declarations::defining_declaration;
use super::extract_cpp_qualified_method_name::extract_cpp_qualified_method_name;
use super::extract_cpp_receiver_type::extract_cpp_receiver_type;
use super::classification::is_cpp_pure_virtual_method_decl;
use super::classification::is_macro_misparsed_type_decl;
use super::recover_mangled_cpp_name::recover_mangled_cpp_name;
use super::declarations::unnamed_type_variable_name;
use super::CppExtractor;
use extract_preparse_text::pre_parse;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use ::shared::{Language, NodeKind};
use ::tree_sitter::Node;
use std::borrow::Cow;
use ::extract_base::tree_sitter::WalkSource;

/// Keywords tree-sitter occasionally reads as function names inside macro-confused scopes.
const CPP_KEYWORDS: [&str; 7] = ["switch", "if", "for", "while", "do", "case", "return"];

impl LanguageHooks for CppExtractor {
    fn pre_parse<'a>(&self, source: &'a str, path: &str) -> Cow<'a, str> {
        pre_parse(path, source, Language::Cpp)
    }
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        extract_cpp_qualified_method_name(node, source)
            .or_else(|| unnamed_type_variable_name(node, source))
            .or_else(|| cpp_written_class_parts(node, source).and_then(|mut parts| parts.pop()))
            .or_else(|| cpp_specialized_function_name(node, source))
    }
    fn declaration_wrapper<'a>(&self, node: Node<'a>) -> Option<Node<'a>> {
        defining_declaration(node)
    }
    fn recover_mangled_name(&self, name: String) -> String {
        recover_mangled_cpp_name(name)
    }
    fn classify_method_in(&self, node: Node, source: &WalkSource<'_>) -> Option<NodeKind> {
        (node.kind() != "field_declaration" || is_cpp_pure_virtual_method_decl(node, source))
            .then_some(NodeKind::Method)
    }
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        extract_cpp_receiver_type(node, source)
    }
    fn class_scope(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let parts = cpp_written_class_parts(node, source)?;
        Some(parts[..parts.len() - 1].join("::")).filter(|scope| !scope.is_empty())
    }
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        c_type_alias_kind(node)
    }
    /// Namespace macros (`NLOHMANN_JSON_NAMESPACE_BEGIN`) and `class MACRO Name : Base { … }` misparse to functions.
    fn misparsed_function(&self, name: &str, node: Node, _source: &WalkSource<'_>) -> bool {
        name.starts_with("namespace") || CPP_KEYWORDS.contains(&name) || is_macro_misparsed_type_decl(node)
    }
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        c_include_import(node, source)
    }
}
