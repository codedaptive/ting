//! `blank_metal_attributes`: the fork's `blankMetalAttributes`.

use ::source_files::js::is_js_space;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank Metal Shading Language `[[attribute]]` annotations (`float4 position [[position]];`, `constant U &u
/// [[buffer(0)]]`, comma lists) to equal-length spaces (#1121): MSL puts them after the declarator, where
/// tree-sitter-cpp misreads a field as a base class. Only `[[name]]`, `[[name(args)]]` and lists of those match, so a
/// subscripted lambda (`arr[[]{…}()]`) never does. Applied to `.metal` files only.
pub(crate) fn blank_metal_attributes(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let mut at = 0;
    while let Some(k) = view[at..].windows(2).position(|w| w == b"[[") {
        let start = at + k;
        match attribute_end(&view, start) {
            Some(end) => {
                out[start..end].fill(u16::from(b' '));
                at = end;
            }
            None => at = start + 1,
        }
    }
    out
}

/// `\[\[\s*NAME(?:\s*,\s*NAME)*\s*\]\]` at `start`, NAME being `[A-Za-z_]\w*(?:\s*\([^()\n]*\))?`.
fn attribute_end(view: &[u8], start: usize) -> Option<usize> {
    let skip = |mut i: usize| {
        while i < view.len() && is_js_space(view[i]) {
            i += 1;
        }
        i
    };
    let mut i = skip(start + 2);
    loop {
        if !view.get(i).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
            return None;
        }
        i = word_end(view, i);
        let open = skip(i);
        if view.get(open) == Some(&b'(') {
            if let Some(len) = view[open + 1..].iter().position(|&b| matches!(b, b'(' | b')' | b'\n')) {
                if view[open + 1 + len] == b')' {
                    i = open + 1 + len + 1;
                }
            }
        }
        let next = skip(i);
        if view.get(next) == Some(&b',') {
            i = skip(next + 1);
            continue;
        }
        return view[next..].starts_with(b"]]").then_some(next + 2);
    }
}
