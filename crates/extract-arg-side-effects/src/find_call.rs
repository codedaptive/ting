//! `find_call`: the call whose called name sits at a `CallPosition` (SPEC rule 59's place positions).

use super::CallPosition;
use extract_xiu::utf16_column;
use ::tree_sitter::{Node, Tree};

/// The first node of kind `call_kind`, in document order, whose called name starts on `call.line` and spans exactly
/// the UTF-16 columns `[call.col, call.end_col)` of `text`; `None` when there is none.
pub(super) fn find_call<'tree>(tree: &'tree Tree, text: &str, call_kind: &str, call: CallPosition) -> Option<Node<'tree>> {
    let starts = ::kernel::textutil::line_starts(text);
    let spans = |name: Node| {
        name.start_position().row + 1 == call.line as usize
            && utf16_column(text, &starts, name.start_byte()) == call.col
            && utf16_column(text, &starts, name.end_byte()) == call.end_col
    };
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == call_kind && called_name(node).is_some_and(spans) {
            return Some(node);
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return None;
            }
        }
    }
}

/// The called name of `call`: a bare identifier, a path's last segment (Rust), a method's name (Rust field
/// expression) or an attribute's name (Python), looking through a Rust turbofish; `None` for any other callee.
fn called_name(call: Node) -> Option<Node> {
    let mut function = call.child_by_field_name("function")?;
    loop {
        match function.kind() {
            "identifier" => return Some(function),
            "scoped_identifier" => return function.child_by_field_name("name"),
            "field_expression" => return function.child_by_field_name("field"),
            "attribute" => return function.child_by_field_name("attribute"),
            "generic_function" => function = function.child_by_field_name("function")?,
            _ => return None,
        }
    }
}
