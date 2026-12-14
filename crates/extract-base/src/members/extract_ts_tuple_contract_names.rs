//! Direct string arguments of tuple-entry generics are searchable contract methods.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{ExtractedNodeIndex, NativeWalker, NodeExtra};

pub(crate) fn extract_ts_tuple_contract_names(ctx: &mut NativeWalker, value: Node, alias: ExtractedNodeIndex) {
    let mut tuples = Vec::new();
    collect(value, 0, &mut tuples);
    let stack = ctx.node_stack.clone();
    ctx.push_scope(ctx.result.nodes[alias].id.clone());
    for tuple in tuples {
        for entry in tuple.named_children(&mut tuple.walk()).filter(|n| n.kind() == "generic_type") {
            let Some(args) = entry.child_by_field_name("type_arguments") else {
                continue;
            };
            for arg in args.named_children(&mut args.walk()).filter(|n| n.kind() == "literal_type") {
                let Some(string) = arg.named_child(0).filter(|n| n.kind() == "string") else {
                    continue;
                };
                let name = ctx
                    .walk_source()
                    .node_text(string)
                    .trim()
                    .trim_start_matches(['\'', '"', '`'])
                    .trim_end_matches(['\'', '"', '`']);
                if !valid_name(name) {
                    continue;
                }
                ctx.create_node(
                    NodeKind::Method,
                    name,
                    entry,
                    NodeExtra {
                        signature: Some(String::from_utf16_lossy(
                            &ctx.walk_source()
                                .node_text(entry)
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" ")
                                .encode_utf16()
                                .take(120)
                                .collect::<Vec<_>>(),
                        )),
                        qualified_name: Some(format!("{}::{name}", ctx.result.nodes[alias].name)),
                        ..Default::default()
                    },
                );
            }
        }
    }
    ctx.node_stack = stack;
}

fn collect<'t>(node: Node<'t>, depth: usize, tuples: &mut Vec<Node<'t>>) {
    // The pinned search accepts depths zero through six, including a tuple nested at six.
    if depth > 6 {
        return;
    }
    if node.kind() == "tuple_type" {
        tuples.push(node);
    }
    for child in node.named_children(&mut node.walk()) {
        collect(child, depth + 1, tuples);
    }
}
fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '$'))
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$'))
}
