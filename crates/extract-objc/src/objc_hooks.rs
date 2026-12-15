//! Objective-C's preparse, names, bodies, implementations, messages and includes (objc.ts `objcExtractor` at
//! 4fdda779). Objective-C is a C superset: typedef kinds and includes are read exactly as C reads them.

use super::extract_message_call::extract_message_call;
use super::objc_resolve_body::objc_resolve_body;
use super::visit_class_implementation::visit_class_implementation;
use super::ObjcExtractor;
use ::extract_base::tree_sitter::WalkSource;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use extract_base::c_family::{c_include_import, c_type_alias_kind, defining_declaration, unnamed_type_variable_name};
use extract_base::c_family::pre_parse_objc;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::names::objc_method_name;
use crate::names::objc_property_name;
use std::borrow::Cow;

impl LanguageHooks for ObjcExtractor {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        pre_parse_objc(source)
    }
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        visit_class_implementation(node, ctx)
    }
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        extract_message_call(node, ctx)
    }
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        c_include_import(node, source)
    }
    /// A method is named by its selector; an unnamed struct, union or enum defined in a declaration's type takes the
    /// first variable's name, as in C (`static struct { … } placeholder;` is the struct `placeholder`).
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        objc_method_name(node, source).or_else(|| unnamed_type_variable_name(node, source))
    }
    fn resolve_body<'a>(&self, node: Node<'a>, field: &str) -> Option<Node<'a>> {
        objc_resolve_body(node, field)
    }
    /// A struct, union or enum defined in a declaration's type is documented by the comment above the declaration.
    fn declaration_wrapper<'a>(&self, node: Node<'a>) -> Option<Node<'a>> {
        defining_declaration(node)
    }
    fn property_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        objc_property_name(node, source)
    }
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        c_type_alias_kind(node)
    }
}
