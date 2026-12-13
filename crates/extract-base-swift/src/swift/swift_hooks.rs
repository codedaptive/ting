//! Swift names, aggregate classification and imports read the pre-parsed syntax text.

use super::join_swift_composition_continuations::join_swift_composition_continuations;
use super::SwiftExtractor;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, ImportHookOutcome, ImportInfo, LanguageHooks};
use extract_base_positions::WalkSource;
use extract_base_syntax::is_js_whitespace;
use std::borrow::Cow;

impl LanguageHooks for SwiftExtractor {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        join_swift_composition_continuations(source)
    }
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "class_declaration" {
            return None;
        }
        let name = node.child_by_field_name("name")?;
        if name.kind() != "user_type" {
            return None;
        }
        let ids: Vec<Node> = name
            .named_children(&mut name.walk())
            .filter(|child| child.kind() == "type_identifier")
            .collect();
        // An extension of KF.Builder shares Builder's simple name, not the outer type's.
        if ids.len() <= 1 {
            return None;
        }
        ids.last().map(|last| source.node_text(*last).to_string())
    }
    fn classify_class(&self, node: Node) -> NodeKind {
        for child in node.children(&mut node.walk()) {
            match child.kind() {
                "struct" => return NodeKind::Struct,
                "enum" => return NodeKind::Enum,
                _ => {}
            }
        }
        NodeKind::Class
    }
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        let identifier = node
            .named_children(&mut node.walk())
            .find(|child| child.kind() == "identifier");
        let Some(identifier) = identifier else {
            return ImportHookOutcome::Declined;
        };
        ImportHookOutcome::Handled(ImportInfo {
            module_name: source.node_text(identifier).to_string(),
            signature: source.node_text(node).trim_matches(is_js_whitespace).to_string(),
            handled_refs: false,
        })
    }
}
