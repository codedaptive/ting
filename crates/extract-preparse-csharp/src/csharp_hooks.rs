//! C#'s pre-parse, record kinds, file-scoped namespaces and `using` imports (csharp.ts at 4fdda779).

use super::CsharpExtractor;
use extract_preparse_text::pre_parse;
use ::extract_base::is_js_whitespace;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, ImportInfo, LanguageHooks, WalkSource};
use ::shared::{Language, NodeKind};
use ::tree_sitter::Node;
use std::borrow::Cow;

impl LanguageHooks for CsharpExtractor {
    fn pre_parse<'a>(&self, source: &'a str, path: &str) -> Cow<'a, str> {
        pre_parse(path, source, Language::Csharp)
    }
    /// A `record_declaration` with a `struct` keyword child is a `record struct`.
    fn classify_class(&self, node: Node) -> NodeKind {
        if node.kind() == "record_declaration" && node.children(&mut node.walk()).any(|child| child.kind() == "struct") {
            return NodeKind::Struct;
        }
        NodeKind::Class
    }
    /// The `name` field, else the first `qualified_name` or `identifier` child.
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let name = node.child_by_field_name("name").or_else(|| {
            node.named_children(&mut node.walk())
                .find(|child| matches!(child.kind(), "qualified_name" | "identifier"))
        })?;
        Some(source.node_text(name).to_string())
    }
    /// The module is the first `qualified_name` child, else the first `identifier` child.
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        let named: Vec<Node> = node.named_children(&mut node.walk()).collect();
        let Some(module) = ["qualified_name", "identifier"]
            .into_iter()
            .find_map(|kind| named.iter().find(|child| child.kind() == kind))
        else {
            return ImportHookOutcome::Declined;
        };
        ImportHookOutcome::Handled(ImportInfo {
            module_name: source.node_text(*module).to_string(),
            signature: source.node_text(node).trim_matches(is_js_whitespace).to_string(),
            handled_refs: false,
        })
    }
}
