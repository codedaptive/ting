//! JavaScript's walker hooks, fork 4fdda779 languages/javascript.ts:12, 21-60, 93-102. Class member
//! classification, the field body and the import hook are typescript.ts's, shared.

use super::JavaScriptExtractor;
use crate::typescript::{classify_ts_class_member, extract_tsjs_import, resolve_field_body};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use crate::positions::WalkSource;

impl LanguageHooks for JavaScriptExtractor {
    /// A `field_definition` names its key in the `property` field, where TypeScript's uses `name`.
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "field_definition" {
            return None;
        }
        node.child_by_field_name("property")
            .map(|property| source.node_text(property).to_string())
    }
    fn classify_method(&self, node: Node) -> Option<NodeKind> {
        Some(classify_ts_class_member(node))
    }
    fn resolve_body<'a>(&self, node: Node<'a>, field: &str) -> Option<Node<'a>> {
        resolve_field_body(node, field)
    }
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        extract_tsjs_import(node, statement_source)
    }
}
