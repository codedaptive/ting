//! File-scope initialized, pointer and array C declarators are values; prototypes are not.

use extract_base_context::Walker as _;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::docstring_for;
use crate::syntax::initializer_signature;

pub(crate) fn extract_c_variables(ctx: &mut NativeWalker, node: Node) {
    let mut parent = node.parent();
    while let Some(ancestor) = parent {
        if matches!(
            ancestor.kind(),
            "function_definition" | "function_declaration" | "method_definition" | "lambda_expression"
        ) {
            return;
        }
        parent = ancestor.parent();
    }
    for child in node.named_children(&mut node.walk()) {
        if !matches!(child.kind(), "init_declarator" | "pointer_declarator" | "array_declarator")
            && !(ctx.extractor.language() == Language::Objc && child.kind() == "identifier")
        {
            continue;
        }
        let Some(name) = declarator_name(child) else {
            continue;
        };
        let name = ctx.walk_source().node_text(name);
        if name.is_empty() {
            continue;
        }
        ctx.create_node(
            if ctx.extractor.metadata().is_const_in(node, &ctx.walk_source()) {
                NodeKind::Constant
            } else {
                NodeKind::Variable
            },
            name,
            child,
            NodeExtra {
                docstring: docstring_for(node, ctx),
                signature: if child.kind() == "init_declarator" {
                    child
                        .child_by_field_name("value")
                        .map(|n| initializer_signature(ctx.walk_source().node_text(n)))
                } else {
                    None
                },
                is_exported: Some(
                    ctx.extractor
                        .metadata()
                        .is_exported(node, &ctx.walk_source())
                        .unwrap_or(false),
                ),
                ..Default::default()
            },
        );
    }
}

fn declarator_name(mut node: Node) -> Option<Node> {
    // The source follows at most twelve declarator links, never function declarators.
    for _ in 0..12 {
        match node.kind() {
            "identifier" => return Some(node),
            "init_declarator" | "pointer_declarator" | "array_declarator" | "parenthesized_declarator" => {
                node = node.child_by_field_name("declarator")?
            }
            _ => return None,
        }
    }
    None
}
