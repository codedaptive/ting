//! An `@implementation` walks under the class its `@interface` minted (objc.ts `visitNode` at 4fdda779).

use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// For a `class_implementation`: visits each child of its `implementation_definition`s in the scope of the same
/// file's class of that name, minting the class when the file has none (a `.m` without its header's
/// `@interface`). True for every implementation, even one with no name; false for any other node.
pub(super) fn visit_class_implementation(node: Node, ctx: &mut ExtractorContext) -> bool {
    if node.kind() != "class_implementation" {
        return false;
    }
    let source = ctx.walk_source();
    let Some(name) = node.named_children(&mut node.walk()).find(|c| c.kind() == "identifier") else {
        return true;
    };
    let Some(class_id) = class_id(node, source.node_text(name), ctx) else {
        return true;
    };
    ctx.push_scope(class_id);
    let mut cursor = node.walk();
    for definition in node.named_children(&mut cursor).filter(|c| c.kind() == "implementation_definition") {
        for child in definition.named_children(&mut definition.walk()) {
            ctx.visit_node(child);
        }
    }
    ctx.pop_scope();
    true
}

/// The ID of this file's class named `class_name`, created from `node` when there is none.
fn class_id(node: Node, class_name: &str, ctx: &mut ExtractorContext) -> Option<String> {
    let existing =
        ctx.result.nodes.iter().find(|n| n.name == class_name && n.file_path == ctx.file_path && n.kind == NodeKind::Class);
    if let Some(class) = existing {
        return Some(class.id.clone());
    }
    let index = ctx.create_node(NodeKind::Class, class_name, node, NodeExtra::default())?;
    Some(ctx.result.nodes[index].id.clone())
}
