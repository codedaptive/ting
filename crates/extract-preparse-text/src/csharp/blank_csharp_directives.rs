//! `blank_csharp_directives`: the fork's `blankCsharpPreprocessorDirectives` (`languages/csharp.ts`), C#'s `preParse`.

use ::source_files::js::is_line_start;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank C#'s conditional-compilation directive lines (`#if`, `#elif`, `#else`, `#endif`), keeping the code they
/// guard. tree-sitter-c-sharp misparses a `#if` inside an enum member list, and the error can detach the enclosing
/// class's members; with the directive lines gone, every branch parses (both branches of an `#if`/`#else` are kept,
/// so every symbol is indexed whatever the build flags). Each directive becomes spaces from its `#` to the end of
/// its line (a `\r` included, as the fork's `[^\n]*` takes it); the indent and the newline stay, so offsets hold.
/// `#region`, `#pragma` and `#nullable` parse fine and are left alone.
pub(crate) fn blank_csharp_directives(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if !units.contains(&u16::from(b'#')) {
        return out;
    }
    let view = js_view(units);
    let mut at = 0;
    while at < view.len() {
        if !is_line_start(&view, at) {
            at += 1;
            continue;
        }
        let mut i = at;
        while i < view.len() && (view[i] == b' ' || view[i] == b'\t') {
            i += 1;
        }
        let hash = i;
        if view.get(i) != Some(&b'#') {
            at += 1;
            continue;
        }
        i += 1;
        while i < view.len() && (view[i] == b' ' || view[i] == b'\t') {
            i += 1;
        }
        let end = word_end(&view, i);
        if !matches!(&view[i..end], b"if" | b"elif" | b"else" | b"endif") {
            at += 1;
            continue;
        }
        let line_end = view[end..].iter().position(|&b| b == b'\n').map_or(view.len(), |k| end + k);
        for unit in &mut out[hash..line_end] {
            *unit = u16::from(b' ');
        }
        at = line_end;
    }
    out
}
