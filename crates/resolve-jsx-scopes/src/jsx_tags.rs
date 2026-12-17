//! `jsx_tags`: the fork's `JSX_TAG_RE` scan, `/<([A-Z][A-Za-z0-9_]*)(?=[\s/><])/g` (4fdda779
//! callback-synthesizer.ts:67-71).

use shared_text::is_js_whitespace as is_js_space;

/// Each `<Name` the fork's pattern matches in `src`, in order: the byte offset of its `<` and the name. A name ends
/// at whitespace, `/`, `>` or `<`, and that char is not consumed (the `regex` crate has no lookahead, so this scans
/// by hand): `<PaginatedList<Document>` yields both names, the second at its own `<`.
pub fn jsx_tags(src: &str) -> Vec<(usize, &str)> {
    let bytes = src.as_bytes();
    let mut tags = Vec::new();
    let mut from = 0;
    while let Some(offset) = src.get(from..).and_then(|rest| rest.find('<')) {
        let open = from + offset;
        let start = open + 1;
        let end = start
            + bytes[start..]
                .iter()
                .take_while(|&&b| b.is_ascii_alphanumeric() || b == b'_')
                .count();
        let named = bytes.get(start).is_some_and(u8::is_ascii_uppercase);
        let closed = src[end..]
            .chars()
            .next()
            .is_some_and(|c| matches!(c, '/' | '>' | '<') || is_js_space(c));
        if named && closed {
            tags.push((open, &src[start..end]));
            from = end;
        } else {
            from = start;
        }
    }
    tags
}
