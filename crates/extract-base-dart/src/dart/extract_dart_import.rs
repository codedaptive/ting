//! extractImport, fork 4fdda779 languages/dart.ts:751-787.

use super::dart_uri_text::dart_uri_text;
use super::navigation::dart_child;
use ::tree_sitter::Node;
use extract_base_context::{ImportHookOutcome, ImportInfo};
use extract_base_positions::WalkSource;
use extract_base_syntax::is_js_whitespace;

/// The URI of `part '…';`, `import '…';` or `export '…';`, with the directive's trimmed text as its signature.
/// Declined when no URI is found (`part of` has a `part_of_directive`, not this node).
pub(super) fn extract_dart_import(node: Node, source: &WalkSource<'_>) -> ImportHookOutcome {
    let configurable_uri = |holder: Option<Node>| {
        holder
            .and_then(|h| dart_child(h, "configurable_uri"))
            .map(|c| dart_uri_text(dart_child(c, "uri"), source))
    };
    let mut module_name = String::new();
    if node.kind() == "part_directive" {
        module_name = dart_uri_text(dart_child(node, "uri"), source);
    }
    let import_spec = dart_child(node, "library_import").and_then(|l| dart_child(l, "import_specification"));
    if let Some(uri) = configurable_uri(import_spec) {
        module_name = uri;
    }
    if module_name.is_empty() {
        module_name = configurable_uri(dart_child(node, "library_export")).unwrap_or_default();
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
