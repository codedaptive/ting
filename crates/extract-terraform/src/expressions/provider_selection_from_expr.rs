//! A provider-configuration address (`aws`, `aws.east`, `google-beta`) read from an expression.

use super::named_child_of_kind;
use ::extract_base::tree_sitter::WalkSource;
use ::std::collections::VecDeque;
use ::tree_sitter::Node;

/// The first `variable_expr` in breadth-first order decides: a bare name, or a name and one `get_attr` alias.
/// More segments (`var.x.y`), an index, or a function call, conditional or `for` reached first is dynamic: `None`,
/// so the selection stays unresolved rather than guessed.
pub fn provider_selection_from_expr(expr: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut queue = VecDeque::from([expr]);
    while let Some(node) = queue.pop_front() {
        match node.kind() {
            "variable_expr" => return selection(node, source),
            "function_call" | "conditional" | "for_expr" => return None,
            _ => {}
        }
        let mut cursor = node.walk();
        queue.extend(node.named_children(&mut cursor));
    }
    None
}

fn selection(var_expr: Node, source: &WalkSource<'_>) -> Option<String> {
    let head = source.node_text(named_child_of_kind(var_expr, "identifier")?);
    let Some(next) = var_expr.next_named_sibling() else {
        return Some(head.to_string());
    };
    if next.kind() != "get_attr" || next.next_named_sibling().is_some() {
        return None;
    }
    let alias = named_child_of_kind(next, "identifier")?;
    Some(format!("{head}.{}", source.node_text(alias)))
}
