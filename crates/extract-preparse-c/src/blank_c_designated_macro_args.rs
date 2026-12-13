//! `blank_c_designated_macro_args`: the fork's `blankCDesignatedMacroArgs`.

use ::source_files::cpp::RawStrings;
use ::source_files::js::is_js_space;
use ::source_files::js::is_line_start;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank the argument list of a statement-level `MACRO( … );` whose arguments are designated initializers
/// (betaflight's `RESET_CONFIG(pidProfile_t, pidProfile, .pid = { … }, …);`, #1729): tree-sitter-c has no rule for
/// `.field = value` as an argument, and its recovery swallows the functions after it. The arguments become spaces,
/// newlines kept, leaving a call the grammar parses. Line-leading macro-cased name, `);` after; raw strings masked.
/// C only.
pub(crate) fn blank_c_designated_macro_args(units: &[u16]) -> Vec<u16> {
    if !units.contains(&u16::from(b'=')) {
        return units.to_vec();
    }
    let raw = RawStrings::mask(units);
    let source = js_view(&raw.masked);
    let mut out = raw.masked.clone();
    let mut at = 0;
    while at < source.len() {
        let Some(open) = macro_open(&source, at).filter(|_| is_line_start(&source, at)) else {
            at += 1;
            continue;
        };
        let mut depth = 1;
        let mut i = open + 1;
        while i < source.len() && depth > 0 {
            match source[i] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            i += 1;
        }
        if depth != 0 {
            at = open + 1;
            continue;
        }
        let close = i - 1;
        let after = close + 1 + source[close + 1..].iter().take_while(|&&b| is_js_space(b)).count();
        if !has_designator(&source[open + 1..close]) || source.get(after) != Some(&b';') {
            at = open + 1;
            continue;
        }
        out[open + 1..close].iter_mut().filter(|u| **u != u16::from(b'\n')).for_each(|u| *u = u16::from(b' '));
        at = close;
    }
    raw.restore(out)
}

/// `^[ \t]*([A-Z_][A-Z0-9_]*)\s*\(` at `at`: the `(`.
fn macro_open(source: &[u8], at: usize) -> Option<usize> {
    let start = at + source[at..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    if !source.get(start).is_some_and(|&b| b.is_ascii_uppercase() || b == b'_') {
        return None;
    }
    let end = start + source[start..].iter().take_while(|&&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_').count();
    let open = end + source[end..].iter().take_while(|&&b| is_js_space(b)).count();
    (source.get(open) == Some(&b'(')).then_some(open)
}

/// `(^|[,{(\s])(\.[A-Za-z_]\w*|\[[^\]]+\])\s*=[^=]` in `args`.
fn has_designator(args: &[u8]) -> bool {
    (0..args.len()).any(|q| {
        let starts = [(q == 0).then_some(0), (matches!(args[q], b',' | b'{' | b'(') || is_js_space(args[q])).then_some(q + 1)];
        starts.into_iter().flatten().any(|d| {
            let end = match args.get(d) {
                Some(b'.') if args.get(d + 1).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') => word_end(args, d + 1),
                Some(b'[') => match args[d + 1..].iter().position(|&b| b == b']') {
                    Some(n) if n > 0 => d + 1 + n + 1,
                    _ => return false,
                },
                _ => return false,
            };
            let eq = end + args[end..].iter().take_while(|&&b| is_js_space(b)).count();
            args.get(eq) == Some(&b'=') && args.get(eq + 1).is_some_and(|&b| b != b'=')
        })
    })
}
