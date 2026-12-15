//! `find_function`: the function that starts at an index position, with its body when it has one.

use super::FunctionPosition;
use extract_xiu::utf16_column;
use ::shared_model::Language;
use ::tree_sitter::{Node, Tree};

/// The Rust `function_item` or body-less `function_signature_item`, or the Python `function_definition`, in `tree`
/// whose start (1-based line, UTF-16 column) is `position`, with its body when it has one; `None` when no such
/// function starts there.
pub(super) fn find_function<'t>(
    tree: &'t Tree,
    content: &str,
    language: Language,
    position: FunctionPosition,
) -> Option<(Node<'t>, Option<Node<'t>>)> {
    let kinds: &[&str] = match language {
        Language::Rust => &["function_item", "function_signature_item"],
        _ => &["function_definition"],
    };
    let row = usize::try_from(position.start_line.checked_sub(1)?).ok()?;
    let starts = ::kernel::textutil::line_starts(content);
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.start_position().row > row || node.end_position().row < row {
            continue;
        }
        if kinds.contains(&node.kind())
            && node.start_position().row == row
            && utf16_column(content, &starts, node.start_byte()) == position.start_column
        {
            return Some((node, node.child_by_field_name("body")));
        }
        let mut cursor = node.walk();
        stack.extend(node.named_children(&mut cursor));
    }
    None
}
