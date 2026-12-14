//! One `imports` ref per name of a Python `from module import A, B as C` (f2b04c92 tree-sitter.ts:5175-5233).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// Each imported name by its local name (the alias when present, which the resolver's import mapping keys on),
/// in source order; the `from` module and `import *` link nothing.
pub(crate) fn emit_py_from_import_refs(ctx: &mut NativeWalker, node: Node) {
    let module = node.child_by_field_name("module_name").map(|m| ctx.layer.byte_range(m));
    let mut cursor = node.walk();
    let names: Vec<Node> = node
        .named_children(&mut cursor)
        .filter(|child| Some(ctx.layer.byte_range(*child)) != module)
        .filter_map(|child| match child.kind() {
            "aliased_import" => child
                .child_by_field_name("alias")
                .or_else(|| child.child_by_field_name("name"))
                .or_else(|| child.named_child(0)),
            "dotted_name" => Some(child),
            _ => None,
        })
        .collect();
    for name in names {
        let raw = ctx.walk_source().node_text(name);
        let local = raw.rsplit('.').next().unwrap_or(raw);
        if !local.is_empty() {
            ctx.add_ref(local.to_string(), EdgeKind::Imports, name);
        }
    }
}
