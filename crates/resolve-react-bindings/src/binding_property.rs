//! `binding_property`: an object pattern's property, read as the fork's pattern reads it (4fdda779
//! frameworks/react.ts:1909-1913). That pattern uses a back-reference and look-aheads, so it is read by hand.

use crate::identifier_len::identifier_len;
use resolve_framework_object_literal::skip_js_space;

/// Whether `\s*(?:=(?![=>])[\s\S]*)?$` matches at `at`: only blanks are left, or a default follows them.
fn ends_property(text: &str, at: usize) -> bool {
    let p = skip_js_space(text, at);
    p == text.len()
        || (text.as_bytes()[p] == b'=' && !matches!(text.as_bytes().get(p + 1), Some(b'=' | b'>')))
}

/// `Page`, `Page = Fallback`, `default: Home`, `'default': Home`: the property's key and the pattern it binds (the
/// key itself when there is no `:`; empty when the `:` has nothing after it). `None` when `item` is no such property
/// (the fork's `^(?:([A-Za-z_$][\w$]*)|(["'])([^"']*)\2)\s*(?::\s*([\s\S]+?))?\s*(?:=(?![=>])[\s\S]*)?$`).
pub fn binding_property(item: &str) -> Option<(&str, &str)> {
    let b = item.as_bytes();
    let (key, after_key) = match identifier_len(item) {
        0 => {
            let quote = *b.first().filter(|q| matches!(q, b'"' | b'\''))?;
            let close = 1 + b[1..].iter().position(|&c| c == b'"' || c == b'\'')?;
            if b[close] != quote {
                return None;
            }
            (&item[1..close], close + 1)
        }
        len => (&item[..len], len),
    };
    let colon = skip_js_space(item, after_key);
    if b.get(colon) != Some(&b':') {
        return ends_property(item, after_key).then_some((key, key));
    }
    // The lazy value: the shortest run after the `:` and its blanks that only blanks or a default follow.
    let value = skip_js_space(item, colon + 1);
    let end = (value + 1..=item.len())
        .filter(|&x| item.is_char_boundary(x))
        .find(|&x| ends_property(item, x));
    Some((key, end.map_or("", |end| &item[value..end])))
}
