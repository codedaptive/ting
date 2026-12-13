//! `swift_protocol_requirements`: the requirement names a Swift protocol body declares.

use std::collections::BTreeSet;

use tree_sitter::Node;

/// The requirement names the Swift `protocol_body` `body` declares: function requirements by name, `init` for an
/// initializer, property requirements by name, `subscript` for a subscript. Function and initializer requirements
/// are not nodes in the index, so the parse is where they are read. `source` is the text `body` was parsed from.
pub(super) fn swift_protocol_requirements(body: Node, source: &str) -> BTreeSet<String> {
    let text = |n: Node| source[n.byte_range()].to_string();
    let mut cursor = body.walk();
    body.named_children(&mut cursor)
        .filter_map(|c| match c.kind() {
            "protocol_function_declaration" => c.child_by_field_name("name").map(text),
            "init_declaration" => Some("init".to_string()),
            "protocol_property_declaration" => c
                .child_by_field_name("name")
                .and_then(|p| p.child_by_field_name("bound_identifier"))
                .map(text),
            "subscript_declaration" => Some("subscript".to_string()),
            _ => None,
        })
        .collect()
}
