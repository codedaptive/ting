//! Then, else and elif constraints, including Swift's field-span conditions and Kotlin's ordered arms.
use crate::{branch_condition_text, branch_if_parts, BranchGuard};
use tree_sitter::Node;
pub(crate) fn branch_if_guards(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
    language: &str,
) -> Vec<BranchGuard> {
    match language {
        "swift" => return swift(parent, child, source),
        "kotlin" => return kotlin(parent, child, source),
        _ => {}
    }
    let field = |name| parent.child_by_field_name(name).is_some_and(|n| n.id() == child.id());
    let text = branch_condition_text(parent.child_by_field_name("condition"), source);
    if text.is_empty() {
        return Vec::new();
    }
    if field("consequence") {
        return vec![BranchGuard { text, negated: false }];
    }
    if !field("alternative") && !matches!(child.kind(), "elif_clause" | "else_clause") {
        return Vec::new();
    }
    let mut out = vec![BranchGuard { text, negated: true }];
    if language != "python" {
        return out;
    }
    let mut cursor = parent.walk();
    for node in parent
        .named_children(&mut cursor)
        .take_while(|n| n.id() != child.id())
        .filter(|n| n.kind() == "elif_clause")
    {
        let text = branch_condition_text(node.child_by_field_name("condition"), source);
        if !text.is_empty() {
            out.push(BranchGuard { text, negated: true });
        }
    }
    out
}
fn kotlin(parent: Node<'_>, child: Node<'_>, source: &str) -> Vec<BranchGuard> {
    let Some((text, _, _)) = branch_if_parts(parent, source, "kotlin") else {
        return Vec::new();
    };
    if text.is_empty() {
        return Vec::new();
    }
    let mut cursor = parent.walk();
    let arms =
        parent.named_children(&mut cursor).filter(|n| n.kind() == "control_structure_body").collect::<Vec<_>>();
    let Some(at) = arms.iter().position(|n| n.id() == child.id()) else {
        return Vec::new();
    };
    vec![BranchGuard { text, negated: at > 0 }]
}
fn swift(parent: Node<'_>, child: Node<'_>, source: &str) -> Vec<BranchGuard> {
    let Some((text, _, _)) = branch_if_parts(parent, source, "swift") else {
        return Vec::new();
    };
    if text.is_empty() {
        return Vec::new();
    }
    let mut walk = parent.walk();
    if parent.children_by_field_name("condition", &mut walk).any(|n| n.id() == child.id()) {
        return Vec::new();
    }
    let mut cursor = parent.walk();
    let mut after_else = false;
    for node in parent.children(&mut cursor) {
        if node.id() == child.id() {
            break;
        }
        if node.kind() == "else" {
            after_else = true;
        }
    }
    vec![BranchGuard { text, negated: parent.kind() == "guard_statement" || after_else }]
}
