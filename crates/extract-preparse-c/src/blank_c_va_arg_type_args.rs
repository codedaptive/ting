//! `blank_c_va_arg_type_args`: the fork's `blankCVaArgQualifiedTypeArgs`.

use ::source_files::js::is_word;
use ::source_files::js::js_view;

/// Blank a qualified or pointer type argument of `va_arg` (`va_arg(ap, const char *)`), comma included, leaving
/// `va_arg(ap              )`; a one-token type (`va_arg(ap, int)`) parses natively and stays, a function-pointer
/// type has parentheses and never matches. Newlines are kept. The fork rebuilds the call as `va_arg(`, dropping any
/// blanks between `va_arg` and `(`; that is kept too, so such a call shortens the text as it does in the fork.
/// C only.
pub(crate) fn blank_c_va_arg_type_args(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    if !view.windows(6).any(|w| w == b"va_arg") {
        return units.to_vec();
    }
    let mut out = Vec::with_capacity(units.len());
    let mut last = 0;
    let mut at = 0;
    while let Some(k) = view[at..].windows(6).position(|w| w == b"va_arg") {
        let start = at + k;
        at = start + 1;
        if start > 0 && is_word(view[start - 1]) {
            continue;
        }
        let open = start + 6 + view[start + 6..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        if view.get(open) != Some(&b'(') {
            continue;
        }
        let Some(n) = view[open + 1..].iter().position(|&b| matches!(b, b'(' | b')' | b',')) else { continue };
        let comma = open + 1 + n;
        if n == 0 || view[comma] != b',' {
            continue;
        }
        let Some(m) = view[comma..].iter().position(|&b| b == b'(' || b == b')') else { continue };
        let close = comma + m;
        if view[close] != b')' {
            continue;
        }
        at = close + 1;
        if single_token(&view[comma..close]) {
            continue;
        }
        out.extend_from_slice(&units[last..start]);
        out.extend("va_arg(".encode_utf16());
        out.extend_from_slice(&units[open + 1..comma]);
        out.extend(units[comma..close].iter().map(|&u| if u == u16::from(b'\n') || u == u16::from(b'\r') { u } else { u16::from(b' ') }));
        out.push(u16::from(b')'));
        last = close + 1;
    }
    out.extend_from_slice(&units[last..]);
    out
}

/// `^,[ \t]*[A-Za-z_]\w*[ \t]*$`.
fn single_token(rest: &[u8]) -> bool {
    let t = &rest[1..];
    let t = &t[t.iter().take_while(|&&b| b == b' ' || b == b'\t').count()..];
    let t = &t[..t.len() - t.iter().rev().take_while(|&&b| b == b' ' || b == b'\t').count()];
    t.first().is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') && t.iter().all(|&b| is_word(b))
}
