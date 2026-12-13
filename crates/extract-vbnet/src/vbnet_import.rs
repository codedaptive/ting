//! `Imports System.Collections.Generic`, `Imports Alias = Some.Namespace` and `Imports Global.Company.Product`
//! (languages/vbnet.ts:102-116).

use ::extract_base::tree_sitter::ImportInfo;
use ::source_files::js::js_trim_units;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// The module is the statement's last qualified, simple, global-qualified or bare name child, which skips an
/// alias; the signature is the whole statement, trimmed. None when the statement names no module.
pub(crate) fn vbnet_import(node: Node, source: &WalkSource<'_>) -> Option<ImportInfo> {
    let mut cursor = node.walk();
    let children: Vec<Node> = node.named_children(&mut cursor).collect();
    let name = children.into_iter().rev().find(|c| {
        matches!(c.kind(), "qualified_name" | "simple_name" | "global_qualified_name" | "identifier")
    })?;
    let statement: Vec<u16> = source.node_text(node).encode_utf16().collect();
    Some(ImportInfo {
        module_name: source.node_text(name).to_string(),
        signature: String::from_utf16_lossy(js_trim_units(&statement)),
        handled_refs: false,
    })
}
