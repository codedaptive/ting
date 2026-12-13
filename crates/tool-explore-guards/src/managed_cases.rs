//! Read the labels of Java and C# switch cases and expression arms.
use crate::{branch_case_grandparent, branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_java(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    if child.kind() == "switch_label" {
        return None;
    }
    let mut cursor = parent.walk();
    let labels = parent
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "switch_label")
        .map(|n| {
            let mut walk = n.walk();
            n.named_children(&mut walk)
                .map(|v| branch_condition_text(Some(v), source))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    branch_case_label(
        branch_case_grandparent(parent).and_then(|n| n.child_by_field_name("condition")),
        labels.join(", "),
        labels.is_empty(),
        false,
        "default",
        source,
    )
}

pub(crate) fn branch_case_csharp_arm(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    if !parent.child_by_field_name("expression").is_some_and(|n| n.id() == child.id()) {
        return None;
    }
    let value = branch_condition_text(parent.child_by_field_name("pattern"), source);
    let default = value == "_" || value.is_empty();
    branch_case_label(
        parent.parent().and_then(|n| n.child_by_field_name("value")),
        value,
        default,
        false,
        "default",
        source,
    )
}

pub(crate) fn branch_case_csharp_section(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let is_label = |n: Node<'_>| n.kind().ends_with("pattern") || n.kind().ends_with("switch_label");
    if is_label(child) {
        return None;
    }
    let mut cursor = parent.walk();
    let value = parent
        .named_children(&mut cursor)
        .filter(|n| is_label(*n))
        .map(|n| branch_condition_text(Some(n), source))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let default = value.is_empty();
    branch_case_label(
        branch_case_grandparent(parent).and_then(|n| n.child_by_field_name("value")),
        value,
        default,
        false,
        "default",
        source,
    )
}
