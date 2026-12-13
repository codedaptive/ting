use crate::{branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_label(
    subject: Option<Node<'_>>,
    value: String,
    default: bool,
    strict: bool,
    otherwise: &str,
    source: &str,
) -> Option<BranchGuard> {
    let subject = branch_condition_text(subject, source);
    let text = match (default, subject.is_empty()) {
        (true, true) => otherwise.into(),
        (true, false) => format!("{subject}: {otherwise}"),
        (false, true) => value,
        (false, false) => format!("{subject} {} {value}", if strict { "===" } else { "==" }),
    };
    (!text.is_empty()).then_some(BranchGuard { text, negated: false })
}
