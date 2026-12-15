use extract_base_context::Walker as _;
use crate::pascal::named_child_of_kind;
use ::shared_model::{EdgeKind, NodeKind};
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::markup::bare_ref;

/// The name lives on the `declType`, the inner node decides the kind: a `declClass` is a class (with its
/// ancestors and members), a `declIntf` an interface (with its members), a `type` holding a `declEnum` an enum
/// (with its values), and anything else (a plain `type`, a forward declaration) a type alias.
pub(crate) fn extract_pascal_decl_type(ctx: &mut NativeWalker, node: Node) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let name = ctx.walk_source().node_text(name);
    let class = named_child_of_kind(node, "declClass");
    let interface = named_child_of_kind(node, "declIntf");
    let type_child = named_child_of_kind(node, "type");
    if let Some(class) = class {
        let Some(index) = ctx.create_node(NodeKind::Class, name, node, NodeExtra::default()) else {
            return;
        };
        let id = ctx.result.nodes[index].id.clone();
        extract_pascal_inheritance(ctx, class, &id);
        visit_pascal_members(ctx, id, class);
    } else if let Some(interface) = interface {
        if let Some(index) = ctx.create_node(NodeKind::Interface, name, node, NodeExtra::default()) {
            visit_pascal_members(ctx, ctx.result.nodes[index].id.clone(), interface);
        }
    } else if let Some(declared) = type_child.and_then(|t| named_child_of_kind(t, "declEnum")) {
        if let Some(index) = ctx.create_node(NodeKind::Enum, name, node, NodeExtra::default()) {
            extract_pascal_enum_values(ctx, ctx.result.nodes[index].id.clone(), declared);
        }
    } else {
        // A plain `type TFoo = string`, or no inner type: a forward declaration or a simple alias.
        ctx.create_node(NodeKind::TypeAlias, name, node, NodeExtra::default());
    }
}

/// Each named child of a class or interface body, visited with the type's node as its parent.
fn visit_pascal_members(ctx: &mut NativeWalker, owner: String, body: Node) {
    ctx.push_scope(owner);
    ctx.visit_named_children(body);
    ctx.pop_scope();
}

/// One enum member per named `declEnumValue`, contained by the enum.
fn extract_pascal_enum_values(ctx: &mut NativeWalker, owner: String, declared: Node) {
    ctx.push_scope(owner);
    let mut cursor = declared.walk();
    for value in declared.named_children(&mut cursor) {
        if value.kind() != "declEnumValue" {
            continue;
        }
        if let Some(name) = value.child_by_field_name("name") {
            let name = ctx.walk_source().node_text(name);
            ctx.create_node(NodeKind::EnumMember, name, value, NodeExtra::default());
        }
    }
    ctx.pop_scope();
}

/// The `typeref` children of a `declClass`, in order: the first is the class it extends, every later one an
/// interface it implements. Each is a reference from `class_id` at the ancestor's name.
pub(crate) fn extract_pascal_inheritance(ctx: &mut NativeWalker, declared: Node, class_id: &str) {
    let mut cursor = declared.walk();
    let ancestors = declared.named_children(&mut cursor).filter(|c| c.kind() == "typeref");
    for (i, ancestor) in ancestors.enumerate() {
        let kind = if i == 0 { EdgeKind::Extends } else { EdgeKind::Implements };
        let (line, column) = ctx.position(ctx.layer.start_position(ancestor).row, ctx.layer.start_byte(ancestor));
        let name = ctx.walk_source().node_text(ancestor).to_string();
        ctx.result
            .unresolved_references
            .push(bare_ref(class_id, name, kind, line, column));
    }
}
