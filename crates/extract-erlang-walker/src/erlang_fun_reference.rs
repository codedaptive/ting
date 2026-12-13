//! Fun values reference their written arity; a variable module/function has no static target.

use super::atom_text;
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn erlang_fun_reference(node: Node, ctx: &mut ExtractorContext) {
    let Some(function) = node.child_by_field_name("fun").filter(|n| n.kind() == "atom") else {
        return;
    };
    let mut name = atom_text(function, &ctx.walk_source());
    if node.kind() == "external_fun" {
        let Some(module) =
            node.child_by_field_name("module").and_then(|n| n.child_by_field_name("name")).filter(|n| n.kind() == "atom")
        else {
            return;
        };
        name = format!("{}::{name}", atom_text(module, &ctx.walk_source()));
    }
    if let Some(arity) = node.child_by_field_name("arity").and_then(|n| n.child_by_field_name("value")) {
        name.push('/');
        name.push_str(ctx.walk_source().node_text(arity));
    }
    ctx.add_ref(name, EdgeKind::References, node);
}
