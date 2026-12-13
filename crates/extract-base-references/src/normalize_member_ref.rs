//! Member values retain only statically meaningful receivers (function-ref.ts normalizeSpecial).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn normalize_member_ref<'t>(node: Node<'t>, source: &WalkSource<'_>) -> Vec<(String, Node<'t>, bool)> {
    let found = match node.kind() {
        "member_expression" => node
            .child_by_field_name("object")
            .zip(node.child_by_field_name("property"))
            .filter(|(object, prop)| object.kind() == "this" && prop.kind() == "property_identifier")
            .map(|(_, prop)| (format!("this.{}", source.node_text(prop)), prop, false)),
        "member_access_expression" => {
            let receiver = node.child_by_field_name("expression");
            let is_this = receiver.map_or_else(
                || source.node_text(node).starts_with("this."),
                |r| matches!(r.kind(), "this" | "this_expression"),
            );
            node.child_by_field_name("name")
                .filter(|_| is_this)
                .map(|name| (source.node_text(name).into(), name, false))
        }
        "attribute" => node
            .child_by_field_name("attribute")
            .filter(|_| path(source.node_text(node)))
            .map(|name| (source.node_text(node).into(), name, true)),
        "selector_expression" => node
            .child_by_field_name("field")
            .zip(node.child_by_field_name("operand"))
            .and_then(|(field, operand)| {
                let name = format!("{}.{}", source.node_text(operand), source.node_text(field));
                path(&name).then_some((name, field, true))
            }),
        _ => None,
    };
    found.into_iter().collect()
}

fn path(name: &str) -> bool {
    name.contains('.')
        && name.split('.').all(|part| {
            part.as_bytes().first().is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}
