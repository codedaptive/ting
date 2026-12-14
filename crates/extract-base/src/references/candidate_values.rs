//! Select only value positions, excluding parameter storage and destructuring aliases.

use crate::references::CaptureMode;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub fn candidate_values<'t>(node: Node<'t>, mode: CaptureMode, field: Option<&str>, source: &WalkSource<'_>) -> Vec<Node<'t>> {
    let last = || node.named_child(node.named_child_count().saturating_sub(1));
    let selected = || field.and_then(|f| node.child_by_field_name(f));
    match mode {
        CaptureMode::Args | CaptureMode::List => {
            let mut cursor = node.walk();
            node.named_children(&mut cursor).collect()
        }
        CaptureMode::Rhs => {
            let Some(rhs) = (if field.is_some() { selected() } else { last() }) else {
                return vec![];
            };
            let lhs = node
                .child_by_field_name("left")
                .or_else(|| node.child_by_field_name("lhs"))
                .or_else(|| node.child_by_field_name("target"))
                .or_else(|| (node.named_child_count() >= 2).then(|| node.named_child(0)).flatten());
            // The lhs tail equal to the rhs is a self-alias. The fork's tail is `([A-Za-z_$][A-Za-z0-9_$]*)\s*$` (function-ref.ts:467), which starts with a letter, `_` or `$`; this one also keeps leading digits.
            // No identifier starts with a digit, so the two differ only when the lhs ends in a tuple index or numeric literal (`self.0 = 0` is skipped here, captured in the fork) or in error-recovered text; a numeric rhs names no function.
            if lhs.is_some_and(|lhs| {
                let text = source.node_text(lhs).trim_end();
                let start = text
                    .char_indices()
                    .rfind(|&(_, c)| !c.is_ascii_alphanumeric() && c != '_' && c != '$')
                    .map_or(0, |(i, c)| i + c.len_utf8());
                !text[start..].is_empty() && text[start..] == *source.node_text(rhs).trim()
            }) {
                return vec![];
            }
            vec![rhs]
        }
        CaptureMode::Value => selected().or_else(last).into_iter().collect(),
        CaptureMode::Varinit => {
            let name = node
                .child_by_field_name("name")
                .or_else(|| node.child_by_field_name("pattern"));
            if name.is_some_and(|n| {
                matches!(
                    n.kind(),
                    "object_pattern" | "array_pattern" | "tuple_pattern" | "struct_pattern"
                )
            }) {
                return vec![];
            }
            if field.is_some() {
                return selected().into_iter().collect();
            }
            last()
                .filter(|n| node.named_child_count() >= 2 && name.is_none_or(|name| n.id() != name.id()))
                .into_iter()
                .collect()
        }
    }
}
