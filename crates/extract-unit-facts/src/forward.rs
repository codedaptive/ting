//! Recognize the one call whose result is returned unchanged.
use super::{Node, Text};

fn only(n: Node) -> Option<Node> {
    let mut children = (0..n.named_child_count())
        .filter_map(|i| n.named_child(i))
        .filter(|c| !c.is_extra());
    let child = children.next()?;
    children.next().is_none().then_some(child)
}

pub(super) fn forwarded(n: Node, text: Text, python: bool) -> Option<u32> {
    let body = n.child_by_field_name("body").filter(|b| !b.has_error())?;
    let mut expr = only(body)?;
    if expr.kind() == "expression_statement" {
        expr = only(expr)?;
        if expr.kind() != "return_expression" {
            return None;
        }
    }
    if matches!(expr.kind(), "return_statement" | "return_expression") {
        expr = only(expr)?;
    } else if python {
        return None;
    }
    while expr.kind() == "parenthesized_expression" {
        expr = only(expr)?;
    }
    if !matches!(expr.kind(), "call" | "call_expression") {
        return None;
    }
    let fun = expr.child_by_field_name("function")?;
    if !matches!(
        fun.kind(),
        "identifier" | "scoped_identifier" | "attribute" | "field_expression" | "generic_function"
    ) {
        return None;
    }
    let mut nodes = vec![expr];
    while let Some(node) = nodes.pop() {
        if node != expr && matches!(node.kind(), "call" | "call_expression" | "macro_invocation") {
            return None;
        }
        nodes.extend((0..node.named_child_count()).filter_map(|i| node.named_child(i)));
    }
    // Supplying a key, default or computation specializes a call instead of forwarding it.
    let parameters = super::pattern::parameters(n.child_by_field_name("parameters")?, text);
    let args = expr.child_by_field_name("arguments")?;
    for arg in (0..args.named_child_count())
        .filter_map(|i| args.named_child(i))
        .filter(|a| !a.is_extra())
    {
        let arg = match arg.kind() {
            "keyword_argument" | "reference_expression" => arg.child_by_field_name("value")?,
            "list_splat" | "dictionary_splat" => only(arg)?,
            _ => arg,
        };
        if !matches!(arg.kind(), "identifier" | "self") || !parameters.contains(&text(arg)) {
            return None;
        }
    }
    Some(expr.start_position().row as u32 + 1)
}
