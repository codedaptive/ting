//! `blank_c_prefixed_decl_macros`: the fork's `blankCFileScopePrefixedDeclMacros`.

use ::source_files::cpp::RawStrings;
use ::source_files::js::js_trim;
use ::source_files::js::js_view;
use ::source_files::js::line_ranges;
use ::source_files::js::quoted_paren_close;

/// Blank a whole line that is a `static`/`extern`-prefixed ALL-CAPS declaration macro ending in `;`
/// (`static DEFINE_PER_CPU(struct llist_head, list);`, `static DECLARE_WORK(w, f);`): a storage class before a call
/// is never C. The parentheses must balance on the line (literals skipped); an initializer form (`) = {`) is left
/// to `rewrite_c_prefixed_decl_macro_initializers`. `\r` and newlines stay; raw strings are masked. C only.
pub(crate) fn blank_c_prefixed_decl_macros(units: &[u16]) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let view = js_view(&raw.masked);
    let mut out = raw.masked.clone();
    let mut changed = false;
    for (s, e) in line_ranges(&view) {
        let line = &view[s..e];
        let Some(open) = head(line) else { continue };
        let Some(close) = quoted_paren_close(line, open) else { continue };
        let rest = &line[close + 1..];
        if js_trim(rest.strip_suffix(b"\r").unwrap_or(rest)) != b";" {
            continue;
        }
        out[s..e].iter_mut().filter(|u| **u != u16::from(b'\r')).for_each(|u| *u = u16::from(b' '));
        changed = true;
    }
    if !changed {
        return units.to_vec();
    }
    raw.restore(out)
}

/// `^[ \t]*(?:static|extern)[ \t]+[A-Z][A-Z0-9_]{2,}[ \t]*\(` on a line: the `(`.
fn head(line: &[u8]) -> Option<usize> {
    let blanks = |i: usize| line[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let i = blanks(0);
    let kw = [&b"static"[..], b"extern"].into_iter().find(|k| line[i..].starts_with(k))?;
    let name = i + kw.len() + blanks(i + kw.len());
    if name == i + kw.len() || !line.get(name).is_some_and(u8::is_ascii_uppercase) {
        return None;
    }
    let end = name + line[name..].iter().take_while(|&&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_').count();
    let open = end + blanks(end);
    (end - name >= 3 && line.get(open) == Some(&b'(')).then_some(open)
}
