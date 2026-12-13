//! cobol.ts:183-190: a run of DATA DIVISION entries read as data items.

use super::{is_js_space_char, js_trimmed, named_children, DataItem};
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// One slot per entry: a `data_description` as its item, anything else (COPY, EXEC) as `None`. The level is
/// JavaScript's `parseInt` of the `level_number` child's text, 1 when there is no such child or no number.
pub(crate) fn read_data_items<'t>(entries: &[Node<'t>], source: WalkSource<'t>) -> Vec<Option<DataItem<'t>>> {
    entries
        .iter()
        .map(|&entry| {
            if entry.kind() != "data_description" {
                return None;
            }
            let children = named_children(entry);
            let text_of = |kind: &str| children.iter().find(|c| c.kind() == kind).map(|c| source.node_text(*c));
            let level = text_of("level_number").and_then(js_parse_int).unwrap_or(1);
            let name = text_of("entry_name").map(js_trimmed);
            Some(DataItem { node: entry, level, name })
        })
        .collect()
}

/// JavaScript's `parseInt(text, 10)`: leading whitespace, an optional sign, then the longest run of digits; None
/// when there are no digits. A run too long for `i64` saturates, as JavaScript's grows past every level number.
fn js_parse_int(text: &str) -> Option<i64> {
    let text = text.trim_start_matches(is_js_space_char);
    let (negative, digits) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let run: Vec<i64> = digits.bytes().take_while(u8::is_ascii_digit).map(|b| i64::from(b - b'0')).collect();
    if run.is_empty() {
        return None;
    }
    let value = run.iter().fold(0i64, |acc, d| acc.saturating_mul(10).saturating_add(*d));
    Some(if negative { -value } else { value })
}
