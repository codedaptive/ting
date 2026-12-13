//! C's names, declaration wrappers, typedef kinds and includes (c-cpp.ts `cExtractor` at 4fdda779).

use super::c_include_import::c_include_import;
use super::declarations::c_type_alias_kind;
use super::declarations::defining_declaration;
use super::recover_mangled_cpp_name::recover_mangled_cpp_name;
use super::recover_single_arg_macro_defined_name::recover_single_arg_macro_defined_name;
use super::declarations::unnamed_type_variable_name;
use super::CExtractor;
use extract_preparse_text::pre_parse;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use ::shared::{Language, NodeKind};
use ::tree_sitter::Node;
use std::borrow::Cow;
use ::extract_base::tree_sitter::WalkSource;

impl LanguageHooks for CExtractor {
    fn pre_parse<'a>(&self, source: &'a str, path: &str) -> Cow<'a, str> {
        pre_parse(path, source, Language::C)
    }
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        recover_single_arg_macro_defined_name(node, source).or_else(|| unnamed_type_variable_name(node, source))
    }
    /// A struct, union or enum defined in a declaration's type is documented by the comment above the declaration.
    fn declaration_wrapper<'a>(&self, node: Node<'a>) -> Option<Node<'a>> {
        defining_declaration(node)
    }
    fn recover_mangled_name(&self, name: String) -> String {
        recover_mangled_cpp_name(name)
    }
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        c_type_alias_kind(node)
    }
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        c_include_import(node, source)
    }
}
