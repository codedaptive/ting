//! Named C++ namespace blocks and C# block namespaces scope only their own body (f2b04c92 tree-sitter.ts:1617-1656).

use extract_base_context::Walker as _;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};

/// True when `node` was a named namespace whose body this walked. An anonymous C++ namespace is left to the
/// generic walk, so its contents stay bare as call sites spell them.
pub(crate) fn visit_namespace(ctx: &mut NativeWalker, node: Node) -> bool {
    match (ctx.extractor.language(), node.kind()) {
        (Language::Cpp, "namespace_definition") => visit_cpp_namespace(ctx, node),
        (Language::Csharp, "namespace_declaration") => visit_csharp_namespace(ctx, node),
        _ => false,
    }
}

/// The name prefixes qualified names while the body is walked; no node is minted.
fn visit_cpp_namespace(ctx: &mut NativeWalker, node: Node) -> bool {
    let Some(name) = node
        .child_by_field_name("name")
        .map(|n| ctx.walk_source().node_text(n).to_string())
        .filter(|n| !n.is_empty())
    else {
        return false;
    };
    ctx.namespace_prefix.push(name);
    ctx.visit_named_children(node);
    ctx.namespace_prefix.pop();
    true
}

/// A namespace written inside another is `Outer.Inner` and takes the outer one's place on the scope.
fn visit_csharp_namespace(ctx: &mut NativeWalker, node: Node) -> bool {
    let Some(name) = ctx.extractor.hooks().extract_package(node, &ctx.walk_source()) else {
        return false;
    };
    let outer = ctx.state.node_stack.last().and_then(|top| {
        ctx.state.result
            .nodes
            .iter()
            .find(|n| n.id == *top && n.kind == NodeKind::Namespace)
            .map(|n| (n.id.clone(), n.name.clone()))
    });
    if outer.is_some() {
        ctx.state.node_stack.pop();
    }
    let full = outer
        .as_ref()
        .map_or_else(|| name.clone(), |(_, outer)| format!("{outer}.{name}"));
    let created = ctx.create_node(NodeKind::Namespace, &full, node, NodeExtra::default());
    if let Some(index) = created {
        ctx.state.node_stack.push(ctx.state.result.nodes[index].id.clone());
    }
    ctx.visit_named_children(node);
    if created.is_some() {
        ctx.state.node_stack.pop();
    }
    if let Some((id, _)) = outer {
        ctx.state.node_stack.push(id);
    }
    true
}
