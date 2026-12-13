//! Literal modules are static imports; substitutions or expressions choose the module at runtime.
use ::search::search::is_js_whitespace;
fn skip_space(text: &str, start: usize) -> usize {
    text.get(start..)
        .and_then(|tail| tail.char_indices().find(|(_, c)| !is_js_whitespace(*c)).map(|(i, _)| start + i))
        .unwrap_or(text.len())
}
pub(super) fn is_runtime_import_argument(stripped: &str, original: &str, start: usize) -> bool {
    let i = skip_space(stripped, start);
    let Some(&quote) = stripped.as_bytes().get(i) else {
        return true;
    };
    if quote == b')' {
        return false;
    }
    if !matches!(quote, b'\'' | b'"' | b'`') {
        return true;
    }
    let Some(close) =
        stripped.as_bytes().get(i + 1..).and_then(|tail| tail.iter().position(|&b| b == quote)).map(|p| i + 1 + p)
    else {
        return false;
    };
    if quote == b'`' {
        let mut k = i + 1;
        while k < close {
            if original.as_bytes().get(k) == Some(&b'\\') {
                k += 2;
                continue;
            }
            if original.as_bytes().get(k) == Some(&b'$') && original.as_bytes().get(k + 1) == Some(&b'{') {
                return true;
            }
            k += 1;
        }
    }
    let j = skip_space(stripped, close + 1);
    !matches!(stripped.as_bytes().get(j), Some(b')' | b','))
}
