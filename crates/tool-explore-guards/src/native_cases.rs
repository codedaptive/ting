//! Read guards from Go and C switches and Kotlin when expressions.
use crate::{branch_case_grandparent, branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_go(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let value = parent
        .child_by_field_name("value")
        .or_else(|| parent.child_by_field_name("type"))
        .or_else(|| parent.child_by_field_name("communication"));
    if value.is_some_and(|n| n.id() == child.id()) {
        return None;
    }
    let subject = if parent.kind() == "communication_case" {
        None
    } else {
        parent.parent().and_then(|n| n.child_by_field_name("value"))
    };
    branch_case_label(
        subject,
        branch_condition_text(value, source),
        parent.kind() == "default_case",
        false,
        "default",
        source,
    )
}

pub(crate) fn branch_case_c(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let value = parent.child_by_field_name("value");
    if value.is_some_and(|n| n.id() == child.id()) {
        return None;
    }
    branch_case_label(
        branch_case_grandparent(parent).and_then(|n| n.child_by_field_name("condition")),
        branch_condition_text(value, source),
        value.is_none(),
        false,
        "default",
        source,
    )
}

pub(crate) fn branch_case_kotlin(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    if child.kind() != "control_structure_body" {
        return None;
    }
    let when = parent.parent()?;
    let mut walk = when.walk();
    let subject = when.named_children(&mut walk).find(|n| n.kind() == "when_subject");
    let subject_text = branch_condition_text(subject, source);
    let stripped = subject_text.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(&subject_text);
    let mut cursor = parent.walk();
    let conds = parent
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "when_condition")
        .map(|n| branch_condition_text(Some(n), source))
        .collect::<Vec<_>>();
    let text = match (conds.is_empty(), stripped.is_empty()) {
        (true, true) => "else".into(),
        (true, false) => format!("{stripped}: else"),
        (false, true) => conds.join(", "),
        (false, false) => format!("{stripped} == {}", conds.join(", ")),
    };
    Some(BranchGuard { text, negated: false })
}
