//! `fun interface` declarations the grammar misparses (kotlin.ts:353-435 at 4fdda779, visitNode). Pattern 1: an
//! `ERROR` node whose body is the next sibling `lambda_literal`. Pattern 2: a `function_declaration` with an
//! `ERROR` child; its nested classes are siblings the normal traversal visits, and its single abstract method
//! cannot be recovered reliably, so only the interface node is made.

use super::interfaces::fun_interface_name;
use super::interfaces::is_error_class_body;
use super::interfaces::is_fun_interface_node;
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// Declines a `{`-led `ERROR` class body (resolve_body hands its methods to the parent), anything that is not
/// the misparse, and a misparse without a name.
pub(super) fn visit_kotlin_fun_interface(node: Node, ctx: &mut ExtractorContext) -> bool {
    let source = ctx.walk_source();
    if is_error_class_body(node) || !is_fun_interface_node(node, &source) {
        return false;
    }
    let Some(name) = fun_interface_name(node, source) else {
        return false;
    };
    let Some(index) = ctx.create_node(NodeKind::Interface, name, node, NodeExtra::default()) else {
        return false;
    };
    ctx.push_scope(ctx.result.nodes[index].id.clone());
    if node.kind() == "ERROR" {
        if let Some(body) = node.next_sibling().filter(|next| next.kind() == "lambda_literal") {
            for statements in body.named_children(&mut body.walk()).filter(|c| c.kind() == "statements") {
                for statement in statements.named_children(&mut statements.walk()) {
                    ctx.visit_node(statement);
                }
            }
        }
    }
    ctx.pop_scope();
    true
}
