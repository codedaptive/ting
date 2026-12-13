//! `rewrite_cpp_access_macros`: the fork's `rewriteCppAccessMacros`.

use ::source_files::js::is_line_start;
use ::source_files::js::js_view;

/// Rewrite an access specifier spelled as a macro on its own line (nlohmann/json's `JSON_PRIVATE_UNLESS_TESTED:`,
/// Qt's `Q_SIGNALS:`) to the keyword it stands for, padded to the same length: a name with `PRIVATE` reads
/// `private`, with `PROTECTED` `protected`, with `PUBLIC` (or `Q_SIGNALS`, `Q_SLOTS`) `public`. tree-sitter-cpp
/// reads `NAME:` inside a class as an error. A trailing `//` comment may follow the `:`.
pub(crate) fn rewrite_cpp_access_macros(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    if !has_candidate(&view) {
        return out;
    }
    let caps = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_';
    let mut at = 0;
    while at < view.len() {
        if !is_line_start(&view, at) {
            at += 1;
            continue;
        }
        let name_start = at + view[at..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        let name_end = name_start + view[name_start..].iter().take_while(|&&b| caps(b)).count();
        let name = &view[name_start..name_end];
        let colon = name_end + view[name_end..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        let well_formed = name.first().is_some_and(u8::is_ascii_uppercase)
            && name[1..].contains(&b'_')
            && view.get(colon) == Some(&b':')
            && view.get(colon + 1) != Some(&b':')
            && line_ends(&view, colon + 1);
        if !well_formed {
            at += 1;
            continue;
        }
        let has = |w: &[u8]| name.windows(w.len()).any(|x| x == w);
        let keyword: Option<&[u8]> = if has(b"PRIVATE") {
            Some(b"private")
        } else if has(b"PROTECTED") {
            Some(b"protected")
        } else if has(b"PUBLIC") || name == b"Q_SIGNALS" || name == b"Q_SLOTS" {
            Some(b"public")
        } else {
            None
        };
        if let Some(keyword) = keyword.filter(|k| k.len() <= colon - name_start) {
            for (k, unit) in out[name_start..colon].iter_mut().enumerate() {
                *unit = u16::from(keyword.get(k).copied().unwrap_or(b' '));
            }
        }
        at = colon + 1;
    }
    out
}

/// `(?=[ \t]*(?:\/\/[^\n]*)?\r?$)` at `i`, multiline: blanks, perhaps a `//` comment, then the line's end.
fn line_ends(view: &[u8], i: usize) -> bool {
    let i = i + view[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    matches!(view.get(i), None | Some(b'\r' | b'\n')) || view[i..].starts_with(b"//")
}

/// The fork's quick test, `_[A-Z0-9_]*[ \t]*:(?!:)`.
fn has_candidate(view: &[u8]) -> bool {
    view.iter().enumerate().any(|(at, &b)| {
        if b != b'_' {
            return false;
        }
        let mut i = at + 1;
        while i < view.len() && (view[i].is_ascii_uppercase() || view[i].is_ascii_digit() || view[i] == b'_') {
            i += 1;
        }
        while i < view.len() && (view[i] == b' ' || view[i] == b'\t') {
            i += 1;
        }
        view.get(i) == Some(&b':') && view.get(i + 1) != Some(&b':')
    })
}
