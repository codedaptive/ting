//! VB.NET's parsing, declaration, call, member-read and import hooks (languages/vbnet.ts; the walker's VB.NET call
//! and member-read branches, 4fdda779 tree-sitter.ts:5433-5485 and 6897-6988).

use super::{vbnet_call_name, vbnet_import, vbnet_member_read, visit_vbnet_member, VbnetExtractor};
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;
use ::extract_base::tree_sitter::WalkSource;

impl LanguageHooks for VbnetExtractor {
    /// The vendored grammar has no true end-of-file token, so a last line without a newline ends every parse with a
    /// MISSING-newline error on the final statement. Appending one keeps every existing offset.
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        if source.ends_with('\n') {
            Cow::Borrowed(source)
        } else {
            Cow::Owned(format!("{source}\n"))
        }
    }
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        visit_vbnet_member(node, ctx)
    }
    /// Every VB.NET call type is handled here, a call with no static callee name included.
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if ctx.node_stack.last().is_some_and(|id| !id.is_empty()) {
            if let Some(name) = vbnet_call_name(node, &ctx.walk_source()) {
                ctx.add_ref(name, EdgeKind::Calls, node);
            }
        }
        true
    }
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        match vbnet_import(node, statement_source) {
            Some(info) => ImportHookOutcome::Handled(info),
            None => ImportHookOutcome::Declined,
        }
    }
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("name").map(|name| source.node_text(name).to_string())
    }
    /// Member and property statements are direct children of the declaration (the grammar has no body wrapper), and
    /// a Structure tags every member as its own `body` field, so a declaration is its own body.
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        Some(node)
    }
    fn member_read<'tree>(
        &self,
        node: Node<'tree>,
        parent: Option<Node<'tree>>,
        source: &WalkSource<'_>,
    ) -> Option<(String, Node<'tree>)> {
        vbnet_member_read(node, parent, source)
    }
}
