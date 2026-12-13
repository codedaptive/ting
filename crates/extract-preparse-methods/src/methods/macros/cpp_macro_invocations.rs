//! `cpp_macro_invocations`: the fork's `cppMacroInvocations`.

use std::collections::HashSet;

use ::source_files::js::index_of;
use super::super::lex::{literal_close, skip_blank_and_comments};
use super::{cpp_code_scan, without_comments, MacroCall};

/// The invocations of the macros `names` in the code of `units` (`view` their `js_view`; not in a directive, a
/// comment or a literal): each name followed, past blanks and comments, by a `(` whose `)` closes, its arguments
/// split at the top-level commas, comments in them made a space.
pub(crate) fn cpp_macro_invocations(units: &[u16], view: &[u8], names: &HashSet<String>) -> Vec<MacroCall> {
    let n = view.len();
    let mut calls = Vec::new();
    for (at, word_end) in cpp_code_scan(units, view, Some(names)).1 {
        let open = skip_blank_and_comments(view, word_end);
        if view.get(open) != Some(&b'(') {
            continue;
        }
        let mut args = Vec::new();
        let mut depth = 0usize;
        let mut from = open + 1;
        let mut close = None;
        let mut i = open;
        while i < n {
            let c = view[i];
            let next = view.get(i + 1).copied();
            if c == b'"' || c == b'\'' {
                i = literal_close(view, i) - 1;
            } else if c == b'/' && next == Some(b'*') {
                i = index_of(view, b"*/", i + 2).map_or(n, |end| end + 1);
            } else if c == b'/' && next == Some(b'/') {
                i = index_of(view, b"\n", i).map_or(n, |end| end - 1);
            } else if c == b'(' {
                depth += 1;
            } else if c == b')' {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    close = Some(i);
                    break;
                }
            } else if c == b',' && depth == 1 {
                args.push(&units[from..i]);
                from = i + 1;
            }
            i += 1;
        }
        let Some(close) = close else { continue };
        args.push(&units[from..close]);
        let name = String::from_utf16_lossy(&units[at..word_end]);
        calls.push(MacroCall { name, at, end: close + 1, args: args.into_iter().map(without_comments).collect() });
    }
    calls
}
