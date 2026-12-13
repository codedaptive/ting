//! Conditions enclosing one AST child, in innermost-first walk order.
use crate::{branch_case_guard, branch_condition_text, BranchGuard};
use tree_sitter::Node;
pub(crate) fn branch_enclosing_guards(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
    language: &str,
) -> Vec<BranchGuard> {
    match parent.kind() {
        "if_statement" | "if_expression" | "guard_statement" | "elif_clause" => {
            crate::branch_if_guards(parent, child, source, language)
        }
        "ternary_expression" | "conditional_expression" => {
            ternary(parent, child, source, language).into_iter().collect()
        }
        "binary_expression" | "boolean_operator" | "conjunction_expression" | "disjunction_expression" => {
            crate::branch_boolean_guard(parent, child, source).into_iter().collect()
        }
        "catch_clause" | "catch_block" | "except_clause" | "except_group_clause" => {
            caught(parent, child, language).into_iter().collect()
        }
        _ => branch_case_guard(parent, child, source, language).into_iter().collect(),
    }
}
fn ternary(parent: Node<'_>, child: Node<'_>, source: &str, language: &str) -> Option<BranchGuard> {
    if language == "python" {
        let mut cursor = parent.walk();
        let kids = parent.named_children(&mut cursor).collect::<Vec<_>>();
        let [yes, condition, no, ..] = kids.as_slice() else {
            return None;
        };
        if child.id() != yes.id() && child.id() != no.id() {
            return None;
        }
        return Some(BranchGuard {
            text: branch_condition_text(Some(*condition), source),
            negated: child.id() == no.id(),
        });
    }
    let field = |name| parent.child_by_field_name(name).is_some_and(|n| n.id() == child.id());
    let negated = match (field("consequence") || field("if_true"), field("alternative") || field("if_false")) {
        (true, _) => false,
        (_, true) => true,
        _ => return None,
    };
    let text = branch_condition_text(parent.child_by_field_name("condition"), source);
    (!text.is_empty()).then_some(BranchGuard { text, negated })
}
fn caught(parent: Node<'_>, child: Node<'_>, language: &str) -> Option<BranchGuard> {
    let field = |name| parent.child_by_field_name(name).is_some_and(|n| n.id() == child.id());
    let in_body = match language {
        "typescript" | "tsx" | "javascript" | "jsx" => !field("parameter"),
        "swift" => true,
        "python" => child.kind() == "block",
        "kotlin" => child.kind() == "statements",
        _ => field("body"),
    };
    in_body.then_some(BranchGuard { text: "on error".into(), negated: false })
}
