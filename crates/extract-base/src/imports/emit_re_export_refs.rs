//! One `imports` ref per named binding of a TS/JS re-export (f2b04c92 tree-sitter.ts:5011-5039).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// `export { A, B as C } from './y'` links the source-side names `A` and `B`, which the source module defines.
/// `export * from './y'` names no binding and `export { default as X }` cannot be name-matched.
pub fn emit_re_export_refs(ctx: &mut NativeWalker, node: Node) {
    let mut cursor = node.walk();
    let Some(clause) = node.named_children(&mut cursor).find(|c| c.kind() == "export_clause") else {
        return;
    };
    let mut inner = clause.walk();
    let names: Vec<Node> = clause
        .named_children(&mut inner)
        .filter(|spec| spec.kind() == "export_specifier")
        .filter_map(|spec| spec.child_by_field_name("name").or_else(|| spec.named_child(0)))
        .collect();
    for name in names {
        let text = ctx.walk_source().node_text(name);
        if !text.is_empty() && text != "default" {
            ctx.add_ref(text.to_string(), EdgeKind::Imports, name);
        }
    }
}
