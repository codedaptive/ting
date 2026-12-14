use extract_base_context::Walker as _;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
/// A Rust variant or associated const read (`Mode::A`), matched (`Mode::D { .. } =>`) or written `Self::A` in an
/// impl (#2328): the segment before the member, where it is written. A lowercase member is a function, a call's
/// callee is linked by the call, and a path prefix or `use` tree names no member.
pub(crate) fn rust_static_receiver<'tree>(
    ctx: &NativeWalker,
    node: Node<'tree>,
    parent: Option<Node>,
) -> Option<(String, Node<'tree>)> {
    if !matches!(node.kind(), "scoped_identifier" | "scoped_type_identifier") {
        return None;
    }
    let parent = parent.or_else(|| node.parent())?;
    let not_member = match node.kind() {
        "scoped_type_identifier" => parent.kind() != "struct_pattern",
        _ => matches!(
            parent.kind(),
            "scoped_identifier"
                | "scoped_type_identifier"
                | "use_declaration"
                | "use_list"
                | "scoped_use_list"
                | "use_as_clause"
                | "use_wildcard"
        ),
    };
    let callee = parent.kind() == "call_expression"
        && parent
            .child_by_field_name("function")
            .is_some_and(|f| ctx.layer.start_byte(f) == ctx.layer.start_byte(node));
    if not_member || callee {
        return None;
    }
    let member = node.child_by_field_name("name")?;
    let receiver = node
        .child_by_field_name("path")
        .map(|p| match p.kind() {
            "scoped_identifier" => p.child_by_field_name("name"),
            _ => Some(p),
        })?
        .filter(|r| r.kind() == "identifier")?;
    if !ctx
        .walk_source()
        .node_text(member)
        .starts_with(|c: char| c.is_ascii_uppercase())
    {
        return None;
    }
    let text = match ctx.walk_source().node_text(receiver) {
        "Self" => ctx
            .extractor
            .hooks()
            .receiver_type(node, &ctx.walk_source())
            .unwrap_or_default(),
        written => written.to_string(),
    };
    Some((text, receiver))
}
