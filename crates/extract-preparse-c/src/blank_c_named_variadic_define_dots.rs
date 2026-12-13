//! `blank_c_named_variadic_define_dots`: the fork's `blankCNamedVariadicDefineDots`.

use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::line_ranges;
use ::source_files::js::word_end;

/// Blank the dots of a GNU named-variadic `#define` parameter, `#define verbose(env, fmt, args...)` →
/// `args   )`: the `ident...` form errors the directive, plain identifiers parse. It edits a directive line on
/// purpose, so the C pipeline runs it after `restore_directive_lines`. C only.
pub(crate) fn blank_c_named_variadic_define_dots(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    if !view.windows(3).any(|w| w == b"...") {
        return out;
    }
    for (s, e) in line_ranges(&view) {
        if let Some(dots) = named_dots(&view[s..e]) {
            out[s + dots..s + dots + 3].fill(u16::from(b' '));
        }
    }
    out
}

/// `^[ \t]*#[ \t]*define[ \t]+[A-Za-z_]\w*\([^()\n]*?\b\w+\.\.\.` on a line: where the dots start.
fn named_dots(line: &[u8]) -> Option<usize> {
    let blanks = |i: usize| line[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let mut i = blanks(0);
    if line.get(i) != Some(&b'#') {
        return None;
    }
    i += 1 + blanks(i + 1);
    let rest = line[i..].strip_prefix(b"define")?;
    let name = line.len() - rest.len() + blanks(line.len() - rest.len());
    if name == line.len() - rest.len() || !line.get(name).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
        return None;
    }
    let open = word_end(line, name);
    if line.get(open) != Some(&b'(') {
        return None;
    }
    let mut q = open + 1;
    while q < line.len() && !matches!(line[q], b'(' | b')' | b'\n') {
        if is_word(line[q]) && !is_word(line[q - 1]) {
            let end = word_end(line, q);
            if line[end..].starts_with(b"...") {
                return Some(end);
            }
        }
        q += 1;
    }
    None
}
