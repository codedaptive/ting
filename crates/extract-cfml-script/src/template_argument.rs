//! The fork's `templateArgument` (cfscript.ts): `template="x.cfm"` as an argument or attribute.

use super::literal_string;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The literal value of an `assignment_expression` whose left side is the identifier `template` (any case); `None`
/// for any other node or a value built at runtime.
pub(crate) fn template_argument(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.kind() != "assignment_expression" {
        return None;
    }
    let left = node.child_by_field_name("left").filter(|l| l.kind() == "identifier")?;
    if !source.node_text(left).eq_ignore_ascii_case("template") {
        return None;
    }
    literal_string(node.child_by_field_name("right"), source)
}
