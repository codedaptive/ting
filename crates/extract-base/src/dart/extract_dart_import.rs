//! extractImport, fork 4fdda779 languages/dart.ts:751-787.

use super::dart_uri_text::dart_uri_text;
use crate::syntax::named_child_of_kind;
use ::tree_sitter::Node;
use crate::context::{ImportHookOutcome, ImportInfo};
use crate::positions::WalkSource;
use crate::syntax::is_js_whitespace;

/// The URI of `part '…';`, `import '…';` or `export '…';`, with the directive's trimmed text as its signature.
/// Declined when no URI is found (`part of` has a `part_of_directive`, not this node).
pub(super) fn extract_dart_import(node: Node, source: &WalkSource<'_>) -> ImportHookOutcome {
    let configurable_uri = |holder: Option<Node>| {
        holder
            .and_then(|h| named_child_of_kind(h, "configurable_uri"))
            .map(|c| dart_uri_text(named_child_of_kind(c, "uri"), source))
    };
    let mut module_name = String::new();
    if node.kind() == "part_directive" {
        module_name = dart_uri_text(named_child_of_kind(node, "uri"), source);
    }
    let import_spec = named_child_of_kind(node, "library_import").and_then(|l| named_child_of_kind(l, "import_specification"));
    if let Some(uri) = configurable_uri(import_spec) {
        module_name = uri;
    }
    if module_name.is_empty() {
        module_name = configurable_uri(named_child_of_kind(node, "library_export")).unwrap_or_default();
    }
    if module_name.is_empty() {
        return ImportHookOutcome::Declined;
    }
    ImportHookOutcome::Handled(ImportInfo {
        module_name,
        signature: source.node_text(node).trim_matches(is_js_whitespace).to_string(),
        handled_refs: false,
    })
}
