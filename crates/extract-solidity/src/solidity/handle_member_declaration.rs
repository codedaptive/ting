//! Events and errors become fields named by their declaration, so `emit X` and `revert X` calls resolve to them
//! (fork solidity.ts:229-254).

use super::js_trimmed;
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// The fork's `slice(0, 200)` counts UTF-16 units, so the cut does too; a pair it splits reads as U+FFFD.
const SIGNATURE_UNITS: usize = 200;

pub(crate) fn handle_member_declaration(node: Node, ctx: &mut ExtractorContext) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let source = ctx.walk_source();
    let units: Vec<u16> = js_trimmed(source.node_text(node))
        .encode_utf16()
        .take(SIGNATURE_UNITS)
        .collect();
    let extra = NodeExtra {
        signature: Some(String::from_utf16_lossy(&units)),
        ..NodeExtra::default()
    };
    ctx.create_node(NodeKind::Field, source.node_text(name), node, extra);
}
