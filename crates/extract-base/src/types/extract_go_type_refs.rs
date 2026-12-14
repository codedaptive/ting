//! Go aliases and method contracts exclude declaration-local type names only when written bare.

use extract_base_context::Walker as _;
use crate::types::emit_type_ref;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use std::collections::HashSet;

pub fn extract_go_type_refs(ctx: &mut NativeWalker, ty: Node, declaration: Node, owner: &str, exclude_self: bool) {
    let mut declared = HashSet::new();
    if let Some(params) = declaration.child_by_field_name("type_parameters") {
        for param in params.named_children(&mut params.walk()) {
            for name in param.named_children(&mut param.walk()).filter(|n| n.kind() == "identifier") {
                declared.insert(ctx.walk_source().node_text(name));
            }
        }
    }
    if exclude_self {
        if let Some(name) = declaration.child_by_field_name("name") {
            declared.insert(ctx.walk_source().node_text(name));
        }
    }
    collect(ctx, ty, &declared, owner, false);
}

fn collect(ctx: &mut NativeWalker, node: Node, declared: &HashSet<&str>, owner: &str, qualified: bool) {
    stack_guard!();
    if node.kind() == "type_identifier" {
        let name = ctx.walk_source().node_text(node);
        if !matches!(
            name,
            "any"
                | "bool"
                | "byte"
                | "comparable"
                | "complex64"
                | "complex128"
                | "error"
                | "float32"
                | "float64"
                | "int"
                | "int8"
                | "int16"
                | "int32"
                | "int64"
                | "rune"
                | "string"
                | "uint"
                | "uint8"
                | "uint16"
                | "uint32"
                | "uint64"
                | "uintptr"
        ) && (qualified || !declared.contains(name))
        {
            emit_type_ref(ctx, name, node, owner);
        }
        return;
    }
    for child in node.named_children(&mut node.walk()) {
        collect(ctx, child, declared, owner, node.kind() == "qualified_type");
    }
}
