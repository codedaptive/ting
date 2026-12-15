//! `import "X";`, `import {A} from "X";` and `import * as N from "X";` all name the file imported from, the module
//! the import resolver matches on disk; imported names are not read (fork solidity.ts:261-281).

use super::js_trimmed;
use ::extract_base::tree_sitter::ImportInfo;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

pub(crate) fn solidity_import(node: Node, source: &WalkSource<'_>) -> Option<ImportInfo> {
    let path = node.child_by_field_name("source")?;
    let written = source.node_text(first_string_literal(path).unwrap_or(path));
    let unquoted = written.strip_prefix(['"', '\'']).unwrap_or(written);
    let unquoted = unquoted.strip_suffix(['"', '\'']).unwrap_or(unquoted);
    let module_name = js_trimmed(unquoted);
    if module_name.is_empty() {
        return None;
    }
    Some(ImportInfo {
        module_name: module_name.to_owned(),
        signature: js_trimmed(source.node_text(node)).to_owned(),
        handled_refs: false,
    })
}

/// The first `string_literal` in pre-order, the node itself included (web-tree-sitter's `descendantsOfType`).
fn first_string_literal(node: Node) -> Option<Node> {
    if node.kind() == "string_literal" {
        return Some(node);
    }
    let mut cursor = node.walk();
    let children: Vec<Node> = node.children(&mut cursor).collect();
    children.into_iter().find_map(first_string_literal)
}
