//! AST-dependent hooks. A true `visit_node` skips default traversal but still gets a bounded function-ref scan.
//! A true `extract_call` skips only default call extraction, leaving child traversal to the caller.

use crate::{ExtractorContext, ImportHookOutcome};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use std::borrow::Cow;

pub trait LanguageHooks {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Borrowed(source)
    }
    fn is_ambient_function(&self, _node: Node, _file_path: &str) -> bool {
        false
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        false
    }
    fn begin_file(&self, _root: Node, _ctx: &mut ExtractorContext) {}
    fn visit_node(&self, _node: Node, _ctx: &mut ExtractorContext) -> bool {
        false
    }
    fn extract_call(&self, _node: Node, _ctx: &mut ExtractorContext) -> bool {
        false
    }
    /// `statement_source` is the text the statement is read from: the source as written for a re-export
    /// when `re_export_as_written` asks, otherwise the pre-parsed `ctx.source`, read through the walker's layer
    /// either way. `Absent` means the language has no
    /// import hook, which alone permits the generic statement fallback (tree-sitter.ts:4768-4839).
    fn extract_import(&self, _node: Node, _statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        ImportHookOutcome::Absent
    }
    fn extract_package(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    fn resolve_name(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    fn recover_mangled_name(&self, name: String) -> String {
        name
    }
    fn resolve_body<'a>(&self, _node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        None
    }
    fn declaration_wrapper<'a>(&self, _node: Node<'a>) -> Option<Node<'a>> {
        None
    }
    fn body_docstring(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    fn property_name(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    fn classify_class(&self, _node: Node) -> NodeKind {
        NodeKind::Class
    }
    fn classify_method(&self, _node: Node) -> Option<NodeKind> {
        Some(NodeKind::Method)
    }
    fn classify_method_in(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        self.classify_method(node)
    }
    fn type_alias_kind(&self, _node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        None
    }
    fn receiver_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    fn class_scope(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    /// `source` is the text the walk parses, for a hook that compares the node's names.
    fn misparsed_function(&self, _name: &str, _node: Node, _source: &WalkSource<'_>) -> bool {
        false
    }
    fn synthesize_members(&self, _node: Node, _ctx: &mut ExtractorContext) {}
    fn bare_call(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    /// `parent` is the body visitor's traversal parent: `None` for the body root it was handed, so a read is
    /// never judged against a parent the walk did not come from (tree-sitter.ts:7464-7466). `source` is the text the
    /// walk parses, which the read's name is spelled from.
    fn member_read<'tree>(
        &self,
        _node: Node<'tree>,
        _parent: Option<Node<'tree>>,
        _source: &WalkSource<'_>,
    ) -> Option<(String, Node<'tree>)> {
        None
    }
}

impl LanguageHooks for () {}
