//! nix.ts:38-56 `getStaticImportPath`: the project path an import or callPackage argument names, if static.

use super::{is_static_project_path, js_trimmed};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// `arg`'s trimmed text inside any parentheses, with one pair of surrounding double or single quotes removed, when
/// that is a static project path (`is_static_project_path`); `None` otherwise.
pub fn static_import_path(arg: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut current = arg;
    while current.kind() == "parenthesized_expression" {
        let Some(inner) = current.named_child(0) else {
            break;
        };
        current = inner;
    }
    let text = js_trimmed(source.node_text(current));
    let quoted = (text.starts_with('"') && text.ends_with('"')) || (text.starts_with('\'') && text.ends_with('\''));
    let text = if quoted && text.len() >= 2 { text[1..text.len() - 1].to_string() } else { text.to_string() };
    is_static_project_path(&text).then_some(text)
}
