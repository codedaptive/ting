//! Extract each grammar's if condition, true arm and else presence without textual guesswork.
use crate::{branch_condition_text, branch_written_condition};
use tree_sitter::Node;
pub(crate) fn branch_if_parts<'a>(
    node: Node<'a>,
    source: &str,
    language: &str,
) -> Option<(String, Option<Node<'a>>, bool)> {
    let mut cursor = node.walk();
    let children = node.named_children(&mut cursor).collect::<Vec<_>>();
    match (language, node.kind()) {
        ("swift", "if_statement" | "guard_statement") => swift(node, source),
        ("kotlin", "if_expression") => {
            let arms =
                children.iter().filter(|n| n.kind() == "control_structure_body").copied().collect::<Vec<_>>();
            Some((branch_condition_text(children.first().copied(), source), arms.first().copied(), arms.len() > 1))
        }
        (_, "if_statement") => Some((
            branch_condition_text(node.child_by_field_name("condition"), source),
            node.child_by_field_name("consequence"),
            node.child_by_field_name("alternative").is_some()
                || children.iter().any(|n| matches!(n.kind(), "else_clause" | "elif_clause")),
        )),
        _ => None,
    }
}
fn swift<'a>(node: Node<'a>, source: &str) -> Option<(String, Option<Node<'a>>, bool)> {
    let mut walk = node.walk();
    let conditions = node.children_by_field_name("condition", &mut walk).collect::<Vec<_>>();
    let start = conditions.first()?.start_byte();
    let end = conditions.last()?.end_byte();
    let text = branch_written_condition(&source[start..end]);
    let mut cursor = node.walk();
    let body = node.named_children(&mut cursor).find(|n| n.kind() == "statements");
    let mut all = node.walk();
    let has_else = node.children(&mut all).any(|n| n.kind() == "else");
    Some((text, body, has_else))
}
