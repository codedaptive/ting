//! A Swift property inside a type.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::body::extract_static_member_ref;
use crate::context::{DispatchOutcome, NativeWalker, NodeExtra};
use crate::symbols::extract_decorators;
use crate::syntax::swift_property_info;

/// A stored instance property is a field; a `static let`/`static var` a constant/variable of the type; a
/// computed property a property whose getter is walked under it. The wrapper attributes and declared type
/// are the enclosing type's dependencies. Only a created computed property stops the child walk.
pub(crate) fn extract_swift_member_property(ctx: &mut NativeWalker, node: Node) -> DispatchOutcome {
    let owner = ctx.node_stack.last().cloned();
    let (name, is_let, is_computed) = swift_property_info(node, &ctx.walk_source());
    let metadata = ctx.extractor.metadata();
    let mut computed = None;
    if let Some(name) = name {
        let is_static = metadata.is_static_in(node, &ctx.walk_source()).unwrap_or(false);
        let kind = match (is_computed, is_static, is_let) {
            (true, ..) => NodeKind::Property,
            (false, true, true) => NodeKind::Constant,
            (false, true, false) => NodeKind::Variable,
            (false, false, _) => NodeKind::Field,
        };
        let text = ctx.walk_source().node_text(name).to_string();
        let extra = NodeExtra {
            visibility: metadata.visibility_in(node, &ctx.walk_source()),
            is_static: Some(is_static),
            ..NodeExtra::default()
        };
        computed = ctx.create_node(kind, &text, node, extra).filter(|_| is_computed);
    }
    if let Some(owner) = owner {
        if let Some(index) = ctx.result.nodes.iter().position(|n| n.id == owner) {
            extract_decorators(ctx, node, index);
        }
        ctx.extract_variable_type_annotation(node);
        // Wrapper arguments name types by metatype (`@Siblings(through: Pivot.self)`): those are dependencies too.
        let mut cursor = node.walk();
        let modifiers = node.named_children(&mut cursor).find(|c| c.kind() == "modifiers");
        if let Some(modifiers) = modifiers {
            walk_attribute_arguments(ctx, modifiers, None);
        }
    }
    let Some(property) = computed else {
        return DispatchOutcome::ContinueChildren;
    };
    let mut cursor = node.walk();
    let getter = node
        .named_children(&mut cursor)
        .find(|c| matches!(c.kind(), "computed_property" | "protocol_property_requirements"));
    if let Some(getter) = getter {
        ctx.push_scope(ctx.result.nodes[property].id.clone());
        ctx.visit_function_body(getter, "");
        ctx.pop_scope();
    }
    DispatchOutcome::Stop
}

fn walk_attribute_arguments(ctx: &mut NativeWalker, node: Node, parent: Option<Node>) {
    extract_static_member_ref(ctx, node, parent);
    let mut cursor = node.walk();
    let children: Vec<Node> = node.named_children(&mut cursor).collect();
    for child in children {
        walk_attribute_arguments(ctx, child, Some(node));
    }
}
