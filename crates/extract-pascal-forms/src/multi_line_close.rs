//! `multi_line_close`: the fork's multi-line property openers (`dfm-extractor.ts` `multiLineStart` and
//! `multiLineItemStart`).

use ::source_files::js::is_js_space;

/// The unit that closes the multi-line property a DFM line (a `js_view`) opens: `)` when it matches
/// `/=\s*\(\s*$/` (a string list, `Lines.Strings = (`), `>` when it matches `/=\s*<\s*$/` (a collection,
/// `Panels = <`), else None. Both patterns are unanchored at the start, so they ask only that the line's last
/// non-space unit be the opener and the last non-space unit before it be `=`.
pub(crate) fn multi_line_close(line: &[u8]) -> Option<u8> {
    let last_non_space = |text: &[u8]| text.iter().rposition(|&b| !is_js_space(b));
    let open = last_non_space(line)?;
    let close = match line[open] {
        b'(' => b')',
        b'<' => b'>',
        _ => return None,
    };
    let equals = last_non_space(&line[..open])?;
    (line[equals] == b'=').then_some(close)
}
