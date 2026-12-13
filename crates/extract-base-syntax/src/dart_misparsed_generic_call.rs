//! A Dart generic call tree-sitter-dart parsed as two comparisons (f2b04c92 languages/dart.ts:186-252).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// From the `<` of `(ref.read < Repo) > (repoProvider)`: `(callee, type name)`, the node the callee ends with (what a
/// parsed call's argument part follows) and the identifier naming the type argument (`Repo` in `<Repo>` and
/// `<p.Repo>`), when the code is laid out as a call — `<` against the callee, `(` against the `>` — and the type
/// argument has a type-like name. A simple comparison such as `a < b` gives None.
pub fn dart_misparsed_generic_call<'tree>(lt: Node<'tree>, source: &WalkSource<'_>) -> Option<(Node<'tree>, Node<'tree>)> {
    if lt.kind() != "relational_operator" || lt.child(0)?.kind() != "<" {
        return None;
    }
    let inner = lt.parent().filter(|p| p.kind() == "relational_expression")?;
    let outer = inner.parent().filter(|p| p.kind() == "relational_expression")?;
    let left = outer.named_child(0)?;
    if source.byte_range(left) != source.byte_range(inner) {
        return None;
    }
    let gt = outer
        .named_child(1)
        .filter(|g| g.kind() == "relational_operator" && g.child(0).is_some_and(|c| c.kind() == ">"))?;
    let args = outer
        .named_child(2)
        .filter(|a| matches!(a.kind(), "parenthesized_expression" | "record_literal"))?;
    if source.start_byte(args) != source.end_byte(gt) {
        return None;
    }
    // A comment against the `<` is a sibling of its own, so the callee is not against it.
    let before = lt.prev_named_sibling()?;
    if matches!(before.kind(), "comment" | "documentation_comment") || source.end_byte(before) != source.start_byte(lt) {
        return None;
    }
    let head = lt.next_named_sibling().filter(|h| h.kind() == "identifier")?;
    let mut type_name = head;
    let mut rest = head.next_named_sibling();
    if let Some(selector) = rest.filter(|r| {
        r.kind() == "selector"
            && r.named_child(0)
                .is_some_and(|c| c.kind() == "unconditional_assignable_selector")
    }) {
        let accessor = selector.named_child(0)?;
        let mut cursor = accessor.walk();
        type_name = accessor.named_children(&mut cursor).find(|c| c.kind() == "identifier")?;
        rest = selector.next_named_sibling();
    }
    if let Some(arguments) = rest.filter(|r| {
        r.kind() == "selector" && r.named_child_count() == 1 && r.named_child(0).is_some_and(|c| c.kind() == "type_arguments")
    }) {
        rest = arguments.next_named_sibling();
    }
    if rest.is_some() {
        return None;
    }
    let text = source.node_text(type_name);
    let type_like = text
        .trim_start_matches(['_', '$'])
        .starts_with(|c: char| c.is_ascii_uppercase())
        || matches!(text, "int" | "double" | "num" | "bool" | "dynamic" | "void");
    if !type_like {
        return None;
    }
    // `await repo.load<User>(id)` and `-x.size<int>(y)` put the callee under the prefix.
    let mut callee = before;
    while matches!(callee.kind(), "unary_expression" | "await_expression") {
        callee = callee.named_child(callee.named_child_count().checked_sub(1)?)?;
    }
    Some((callee, type_name))
}
