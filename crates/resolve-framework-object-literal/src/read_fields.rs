//! `read_fields`: an object literal's own fields (4fdda779 frameworks/object-literal.ts:77-122).

use crate::match_bracket::match_bracket;
use crate::object_field::ObjectField;
use crate::skip_js_space::skip_js_space;
use crate::skip_string::skip_string;
use resolve_framework_syntax::utf16_width;
use std::collections::HashMap;

/// :95: the fork matches a key in the next 64 UTF-16 units only, so a longer `key:` is not one.
const KEY_WINDOW: u32 = 64;

/// The depth-1 fields of the object whose braces are at byte offsets `start` and `end`, keyed by name. A field's
/// value runs to the next depth-1 `,` or to `end`; strings, templates and nested brackets are stepped over, so their
/// keys never leak out. The first field of a name is kept. An unclosed string or bracket ends the read with the fields
/// found so far.
pub fn read_fields(s: &str, start: usize, end: usize) -> HashMap<&str, ObjectField<'_>> {
    let end = end.min(s.len());
    let mut out = HashMap::new();
    let mut i = start + 1;
    while i < end {
        let Some(step) = step_over(s, i) else {
            return out;
        };
        if let Some(next) = step {
            i = next;
            continue;
        }
        let Some((key, value_at)) = key_at(s, i) else {
            i += 1;
            continue;
        };
        let mut j = value_at;
        while j < end {
            match step_over(s, j) {
                None => return out,
                Some(Some(next)) => j = next,
                Some(None) if s.as_bytes()[j] == b',' => break,
                Some(None) => j += 1,
            }
        }
        if let Some(text) = s.get(value_at..j) {
            out.entry(key).or_insert(ObjectField { text, at: i });
        }
        i = j + 1;
    }
    out
}

/// Past the string, template or bracketed span opening at `i`: `Some(Some(next))`; `Some(None)` when none opens
/// there; `None` when it never closes.
fn step_over(s: &str, i: usize) -> Option<Option<usize>> {
    match s.as_bytes()[i] {
        b'"' | b'\'' | b'`' => skip_string(s, i).map(|close| Some(close + 1)),
        b'{' | b'[' | b'(' => match_bracket(s, i).map(|close| Some(close + 1)),
        _ => Some(None),
    }
}

/// :95: `^([A-Za-z_$][\w$]*)\s*:` at `i`, ASCII `\w` and JavaScript `\s`: the key and the offset after its `:`.
fn key_at(s: &str, i: usize) -> Option<(&str, usize)> {
    let b = s.as_bytes();
    if !(b[i].is_ascii_alphabetic() || b[i] == b'_' || b[i] == b'$') {
        return None;
    }
    let tail = b[i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_' || **c == b'$');
    let key_end = i + 1 + tail.count();
    let colon = skip_js_space(s, key_end);
    (b.get(colon) == Some(&b':') && utf16_width(s, i..colon + 1) <= KEY_WINDOW).then(|| (&s[i..key_end], colon + 1))
}
