//! `rewrite_c_prefixed_decl_macro_initializers`: the fork's `rewriteCPrefixedDeclMacroInitializers`.

use ::source_files::js::is_word;
use ::source_files::js::js_trim;
use ::source_files::js::js_view;
use ::source_files::js::line_ranges;
use ::source_files::js::word_end;

/// Rewrite a two-argument `static CAPS_MACRO(type, name) = {` declaration into the declaration it expands to:
/// `static DEFINE_PER_CPU(struct cpuhp_cpu_state, cpuhp_state) = {` becomes `static struct cpuhp_cpu_state` padded,
/// then `cpuhp_state` at its own column, then `= {` at its own offsets. Blanking would strand the initializer and
/// its function references. Only when the type is a run of type tokens and fits left of the name; the line keeps
/// its length. C only.
pub(crate) fn rewrite_c_prefixed_decl_macro_initializers(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    for (s, e) in line_ranges(&view) {
        let line = &view[s..e];
        let Some((indent, arg1, name, tail)) = parse(line) else { continue };
        let collapsed = collapse(js_trim(&line[arg1.0..arg1.1]));
        let type_like = collapsed.first().is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_')
            && collapsed.iter().all(|&b| is_word(b) || matches!(b, b' ' | b'\t' | b'*'));
        if !type_like {
            continue;
        }
        let mut prefix = line[..indent].to_vec();
        prefix.extend_from_slice(b"static ");
        prefix.extend_from_slice(&collapsed);
        if prefix.len() + 1 > name.0 {
            continue;
        }
        let mut rewritten = prefix.clone();
        rewritten.resize(name.0, b' ');
        rewritten.extend_from_slice(&line[name.0..name.1]);
        rewritten.resize(tail, b' ');
        for (k, &b) in rewritten.iter().enumerate() {
            out[s + k] = u16::from(b);
        }
    }
    out
}

/// `trim().replace(/[ \t]+/g, ' ')` after the trim.
fn collapse(text: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    for &b in text {
        let blank = b == b' ' || b == b'\t';
        if !(blank && matches!(out.last(), Some(b' '))) {
            out.push(if blank { b' ' } else { b });
        }
    }
    out
}

type Span = (usize, usize);

/// `^([ \t]*)static[ \t]+[A-Z][A-Z0-9_]{2,}[ \t]*\(([^();'"]*?),[ \t]*([A-Za-z_]\w*)[ \t]*\)([ \t]*=[ \t]*\{?[ \t]*\r?)$`
/// on a line: the indent's end, the first argument's span, the name's span, and where the tail starts.
fn parse(line: &[u8]) -> Option<(usize, Span, Span, usize)> {
    let blanks = |i: usize| line[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let indent = blanks(0);
    let rest = line[indent..].strip_prefix(b"static")?;
    let name_at = line.len() - rest.len() + blanks(line.len() - rest.len());
    if name_at == line.len() - rest.len() || !line.get(name_at).is_some_and(u8::is_ascii_uppercase) {
        return None;
    }
    let macro_end = name_at + line[name_at..].iter().take_while(|&&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_').count();
    let open = macro_end + blanks(macro_end);
    if macro_end - name_at < 3 || line.get(open) != Some(&b'(') {
        return None;
    }
    let region = line[open + 1..].iter().take_while(|&&b| !matches!(b, b'(' | b')' | b';' | b'\'' | b'"')).count();
    (open + 1..open + 1 + region).filter(|&c| line[c] == b',').find_map(|comma| {
        let name = comma + 1 + blanks(comma + 1);
        if !line.get(name).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
            return None;
        }
        let name_end = word_end(line, name);
        let close = name_end + blanks(name_end);
        if line.get(close) != Some(&b')') || !tail_ok(&line[close + 1..]) {
            return None;
        }
        Some((indent, (open + 1, comma), (name, name_end), close + 1))
    })
}

/// `[ \t]*=[ \t]*\{?[ \t]*\r?$`.
fn tail_ok(t: &[u8]) -> bool {
    let skip = |t: &[u8]| t.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let t = &t[skip(t)..];
    let Some(t) = t.strip_prefix(b"=") else { return false };
    let t = &t[skip(t)..];
    let t = t.strip_prefix(b"{").unwrap_or(t);
    let t = &t[skip(t)..];
    t.is_empty() || t == b"\r"
}
