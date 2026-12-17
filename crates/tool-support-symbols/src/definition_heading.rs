//! `definition_heading`: the heading of one definition's section in a several-definitions answer.

use ::shared_model::Node;

use crate::line_suffix::line_suffix;

/// The fork's `definitionHeading`: the group's first node, `**<qualified name>** (<kind>) — <path>:<line>` (no
/// `:<line>` for line 0).
pub fn definition_heading(group: &[Node]) -> String {
    let Some(head) = group.first() else {
        return String::new();
    };
    format!("**{}** ({}) — {}{}", head.qualified_name, head.kind, head.file_path, line_suffix(head.start_line))
}
