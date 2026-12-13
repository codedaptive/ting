//! `parse_open_tag`: the fork's `parseOpenTag` (`src/extraction/vue-template-calls.ts`).

use ::source_files::js::index_of;
use ::source_files::js::is_js_space;
use super::{OpenTag, TagAttr};

/// The opening tag whose `<` is at `at` in the masked component file (`units`, and its `js_view` `s`), read up to
/// `end`, quote-aware so a `>` inside a quoted value never ends it: the name runs to a space, `/` or `>`; each
/// attribute name to a space, quote, `>`, `/` or `=`, then an optional `=` and a value, quoted (to the same quote,
/// or `end`) or bare (to a space or `>`). A stray `/`, quote or `=` is passed over. A tag that does not end before
/// `end` ends there. Names keep their text as written; as in the fork, the unit at `end` may be looked at.
pub(crate) fn parse_open_tag(units: &[u16], s: &[u8], at: usize, end: usize) -> OpenTag {
    let text = |a: usize, b: usize| String::from_utf16_lossy(&units[a..b]);
    let mut p = at + 1;
    while p < end && !(is_js_space(s[p]) || s[p] == b'/' || s[p] == b'>') {
        p += 1;
    }
    let name = text(at + 1, p);
    let mut attrs = Vec::new();
    while p < end {
        while p < end && is_js_space(s[p]) {
            p += 1;
        }
        if p >= end {
            break;
        }
        if s[p] == b'>' {
            return OpenTag { name, attrs, close: p + 1, self_closing: false };
        }
        if s[p] == b'/' && s.get(p + 1) == Some(&b'>') {
            return OpenTag { name, attrs, close: p + 2, self_closing: true };
        }
        let attr_start = p;
        while p < end && !(is_js_space(s[p]) || matches!(s[p], b'"' | b'\'' | b'>' | b'/' | b'=')) {
            p += 1;
        }
        if p == attr_start {
            p += 1;
            continue;
        }
        let attr_name = text(attr_start, p);
        let mut q = p;
        while q < end && is_js_space(s[q]) {
            q += 1;
        }
        if s.get(q) != Some(&b'=') {
            attrs.push(TagAttr { name: attr_name, value: None });
            continue;
        }
        q += 1;
        while q < end && is_js_space(s[q]) {
            q += 1;
        }
        match s.get(q) {
            Some(&quote) if quote == b'"' || quote == b'\'' => {
                let value_end = index_of(s, &[quote], q + 1).filter(|&c| c <= end).unwrap_or(end);
                // A quote looked at past `end` gives an empty value, as JavaScript's `slice` does.
                attrs.push(TagAttr { name: attr_name, value: Some((q + 1).min(value_end)..value_end) });
                p = value_end + 1;
            }
            _ => {
                let value_start = q;
                while q < end && !(is_js_space(s[q]) || s[q] == b'>') {
                    q += 1;
                }
                attrs.push(TagAttr { name: attr_name, value: Some(value_start..q) });
                p = q;
            }
        }
    }
    OpenTag { name, attrs, close: end, self_closing: false }
}
