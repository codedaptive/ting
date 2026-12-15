//! C's names, declaration wrappers, typedef kinds and includes (c-cpp.ts `cExtractor` at 4fdda779).

use extract_base::c_family::c_include_import;
use extract_base::c_family::c_type_alias_kind;
use extract_base::c_family::defining_declaration;
use super::recover_mangled_cpp_name::recover_mangled_cpp_name;
use super::recover_single_arg_macro_defined_name::recover_single_arg_macro_defined_name;
use extract_base::c_family::unnamed_type_variable_name;
use super::CExtractor;
use extract_base::preprocess;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;
use ::extract_base::tree_sitter::WalkSource;

impl LanguageHooks for CExtractor {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        preprocess::c(source)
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
