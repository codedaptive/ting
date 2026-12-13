//! Swift wrappers that leave a call's target the same (e338c283 tree-sitter.ts:537-554).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// The operand of a Swift call wrapper, or None when `node` is not one. tree-sitter-swift 0.7.4 binds a prefix
/// operator to the path before the first call (`!isReady()` is `(!isReady)()`, `!store.contains(x)` is
/// `(!store.contains)(x)`) and `try`/`await`/`unsafe` before a chain to the part before its last call
/// (`try! A().b()` is `(try! A()).b()`). An implicit member's leading `.` (`.success(x)`) is part of the name, not a
/// wrapper.
pub(crate) fn swift_wrapped_operand<'tree>(node: Node<'tree>, source: &WalkSource<'_>) -> Option<Node<'tree>> {
    let field = match node.kind() {
        "try_expression" | "await_expression" | "unsafe_expression" => "expr",
        "prefix_expression" if !source.node_text(node).starts_with('.') => "target",
        _ => return None,
    };
    node.child_by_field_name(field)
}
