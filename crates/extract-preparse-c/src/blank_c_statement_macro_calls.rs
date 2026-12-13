//! `blank_c_statement_macro_calls`: the fork's `blankCStatementMacroCalls` (fork 4fdda779).

use extract_preparse_common::mask::mask_cpp_code;
use super::{c_statement_lines, statement_macro_close, statement_macro_head};
use ::source_files::cpp::RawStrings;
use ::source_files::js::js_trim;
use ::source_files::js::js_view;
use ::source_files::js::line_ranges;

/// Blank the arguments of an indented lowercase or ALL-CAPS iterator/block macro call (not a keyword), leaving
/// its body intact. Keep `name;` on lines identified as statement starts so the macro can still be referenced;
/// elsewhere blank the whole call to avoid introducing a potentially invalid statement. Parentheses balance on the
/// line or within five continuation lines (no `;` or brace before the close on a continuation), followed by `{` or the
/// next nonempty line starting with a letter, `_` or `{`. Raw strings are masked. C only: in C++ the same shape is
/// a snake_case constructor.
pub(crate) fn blank_c_statement_macro_calls(units: &[u16]) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let view = js_view(&raw.masked);
    let ranges = line_ranges(&view);
    let mut out = raw.masked.clone();
    let line = |k: usize| &view[ranges[k].0..ranges[k].1];
    let mut changed = false;
    let mut statement_lines = None;
    let mut i = 0;
    while i < ranges.len() {
        let current = line(i);
        let Some((ident, open)) = statement_macro_head(current) else {
            i += 1;
            continue;
        };
        let Some((end_line, close)) = statement_macro_close(&view, &ranges, i, open) else {
            i += 1;
            continue;
        };
        if !body_follows(&view, &ranges, end_line, close) {
            i += 1;
            continue;
        }
        blank_call(
            &mut out, &view, &ranges, (i, ident, open), (end_line, close),
            statement_lines.get_or_insert_with(|| c_statement_lines(&mask_cpp_code(&raw.masked)))
                .get(i).copied().unwrap_or(false),
        );
        changed = true;
        i = end_line + 1;
    }
    if !changed {
        return units.to_vec();
    }
    raw.restore(out)
}

/// Accept a brace after the call, or a later nonempty line starting with a letter, `_` or `{` (a body, not an operator).
fn body_follows(view: &[u8], ranges: &[(usize, usize)], end_line: usize, close: usize) -> bool {
    let line = |k: usize| &view[ranges[k].0..ranges[k].1];
    let content = |l: &[u8]| js_trim(l.strip_suffix(b"\r").unwrap_or(l)).to_vec();
    let after = content(&line(end_line)[close + 1..]);
    if !after.is_empty() {
        return after == b"{";
    }
    let next = (end_line + 1..ranges.len()).find(|&n| !content(line(n)).is_empty());
    let starts = next.and_then(|n| content(line(n)).first().copied());
    starts.is_some_and(|b| b.is_ascii_alphabetic() || b == b'_' || b == b'{')
}

/// Blank a matched call without shifting its UTF-16 offsets, retaining `name;` only on a statement-start line.
fn blank_call(
    out: &mut [u16], view: &[u8], ranges: &[(usize, usize)], (i, ident, open): (usize, usize, usize),
    (end_line, close): (usize, usize), keep_name: bool,
) {
    let blank = |out: &mut [u16], from: usize, to: usize, keep_cr: bool| {
        out[from..to].iter_mut().filter(|u| !(keep_cr && **u == u16::from(b'\r'))).for_each(|u| *u = u16::from(b' '));
    };
    let (s, e) = ranges[i];
    let kept = if keep_name {
        let name_len = js_trim(&view[s + ident..s + open]).len();
        out[s + ident + name_len] = u16::from(b';');
        name_len + 1
    } else { 0 };
    if end_line == i {
        blank(out, s + ident + kept, s + close + 1, false);
        return;
    }
    blank(out, s + ident + kept, e, true);
    for &(start, end) in &ranges[i + 1..end_line] {
        blank(out, start, end, true);
    }
    blank(out, ranges[end_line].0, ranges[end_line].0 + close + 1, true);
}
