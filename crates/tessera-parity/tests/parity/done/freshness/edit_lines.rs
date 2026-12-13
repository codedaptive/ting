//! Where an answer shows the edit-while-query case's new function.
use super::{is_source_line, split_raw};

/// The 1-based lines of `text` (a raw answer, capture form; stdout only) that show the edit: the first source line
/// holding `marker`, and the first other line naming the edge from `fn_name` to `callee` (`<fn> → <callee>` in
/// explore's relationships, or node's `**Calls →**` trail naming `<callee> (`). None where it shows neither.
pub fn edit_lines(text: &str, fn_name: &str, callee: &str, marker: &str) -> (Option<usize>, Option<usize>) {
    let edge_words = format!("{fn_name} → {callee}");
    let trail_words = format!("{callee} (");
    let lines = split_raw(text).stdout;
    let find = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|line| pred(line)).map(|at| at + 1);
    let shown = find(&|line| is_source_line(line) && line.contains(marker));
    let edge = find(&|line| {
        !is_source_line(line)
            && (line.contains(&edge_words) || (line.starts_with("**Calls →**") && line.contains(&trail_words)))
    });
    (shown, edge)
}
