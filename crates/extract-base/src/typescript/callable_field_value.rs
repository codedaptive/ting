//! The callable value of a TS/JS class field, the walk shared by classifyTsClassMember and resolveBody
//! (fork 4fdda779 languages/typescript.ts:29-52, 213-241; javascript.ts:33-60).

use ::tree_sitter::Node;

/// The first arrow function or function expression among a `public_field_definition` (TypeScript) or
/// `field_definition` (JavaScript) node's named children, or one among the arguments of a call child
/// (`onScroll = throttle(() => {…})`). Each grammar has only one of the two field kinds, so accepting both
/// matches each language's own check.
pub(crate) fn callable_field_value(node: Node) -> Option<Node> {
    if !matches!(node.kind(), "public_field_definition" | "field_definition") {
        return None;
    }
    for child in node.named_children(&mut node.walk()) {
        if is_function_value(child) {
            return Some(child);
        }
        if child.kind() != "call_expression" {
            continue;
        }
        let Some(args) = child.child_by_field_name("arguments") else {
            continue;
        };
        if let Some(arg) = args.named_children(&mut args.walk()).find(|arg| is_function_value(*arg)) {
            return Some(arg);
        }
    }
    None
}

fn is_function_value(node: Node) -> bool {
    matches!(node.kind(), "arrow_function" | "function_expression")
}
