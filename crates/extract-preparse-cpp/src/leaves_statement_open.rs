//! `leaves_statement_open`: the `mid` test of the fork's `flattenMidStatementConditionals`.

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_trim;

/// Whether `last`, the last code line before a `#if` (trimmed, not empty), leaves a statement or declaration open:
/// it does not end in `;`, `{`, `}` or `*/`, is no label (`^[\w\s]*:$`), no access specifier, and no statement
/// macro written without its `;` (`RAPIDJSON_DIAG_OFF(padded)`).
pub(crate) fn leaves_statement_open(last: &[u8]) -> bool {
    let ends_statement = matches!(last.last(), Some(b';' | b'{' | b'}')) || last.ends_with(b"*/");
    let label = last.ends_with(b":") && last[..last.len() - 1].iter().all(|&b| is_word(b) || is_js_space(b));
    let access = [&b"public"[..], b"private", b"protected"]
        .iter()
        .any(|k| last.strip_prefix(*k).is_some_and(|r| js_trim(r) == b":"));
    !(ends_statement || label || access || statement_macro(last))
}

/// `^[A-Z][A-Z0-9_]*(?:\s*\(.*\))?$`.
fn statement_macro(last: &[u8]) -> bool {
    if !last.first().is_some_and(u8::is_ascii_uppercase) {
        return false;
    }
    let end = last.iter().take_while(|&&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_').count();
    let rest = &last[end..];
    let rest = &rest[rest.iter().take_while(|&&b| is_js_space(b)).count()..];
    rest.is_empty()
        || (rest.len() >= 2 && rest[0] == b'(' && rest.ends_with(b")") && !rest.iter().any(|&b| b == b'\n' || b == b'\r'))
}
