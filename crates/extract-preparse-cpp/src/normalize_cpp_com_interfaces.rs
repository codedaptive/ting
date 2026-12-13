//! `normalize_cpp_com_interfaces`: the fork's `normalizeCppComInterfaces`.

use extract_preparse_common::mask::mask_comments_and_literals;
use ::source_files::js::is_js_space;
use ::source_files::js::is_line_start;
use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Rewrite MSVC's COM `interface` keyword to `struct` (padded to its length) where it opens a type definition:
/// `interface IFoo : IBase {`, `interface IFoo { virtual … }`, or any `interface Name {` in a file that writes
/// `#define interface struct`. Matched on the code with comments, literals and directives masked, so none of them
/// supplies the evidence; every offset stays.
pub(crate) fn normalize_cpp_com_interfaces(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if !js_view(units).windows(9).any(|w| w == b"interface") {
        return out;
    }
    let mut code = js_view(&mask_comments_and_literals(units));
    let has_alias = has_interface_alias(&code);
    mask_directives(&mut code);
    let mut offsets = Vec::new();
    let mut at = 0;
    while at < code.len() {
        let candidates = [is_line_start(&code, at).then_some(at), matches!(code[at], b';' | b'{' | b'}').then_some(at + 1)];
        let Some((keyword, has_base, end)) = candidates.into_iter().flatten().find_map(|from| declaration(&code, from))
        else {
            at += 1;
            continue;
        };
        let body_end = code[end..].iter().position(|&b| b == b'}').map_or(code.len(), |k| end + k);
        let has_virtual = contains_word(&code[end..body_end], b"virtual");
        if has_alias || has_base || has_virtual {
            offsets.push(keyword);
            at = end - 1;
        } else {
            at = end;
        }
    }
    for offset in offsets {
        for (k, &b) in b"struct   ".iter().enumerate() {
            out[offset + k] = u16::from(b);
        }
    }
    out
}

/// `\s*\binterface\s+[A-Za-z_]\w*\s*(:[^;{}]+)?\{` from `from`: the keyword's offset, whether a base clause is
/// written, and the offset past the `{`.
fn declaration(code: &[u8], from: usize) -> Option<(usize, bool, usize)> {
    let skip = |mut i: usize| {
        while i < code.len() && is_js_space(code[i]) {
            i += 1;
        }
        i
    };
    let keyword = skip(from);
    if !code[keyword..].starts_with(b"interface") || (keyword > 0 && is_word(code[keyword - 1])) {
        return None;
    }
    let name = skip(keyword + 9);
    if name == keyword + 9 || !code.get(name).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
        return None;
    }
    let mut i = skip(word_end(code, name));
    let mut has_base = false;
    if code.get(i) == Some(&b':') {
        let len = code[i + 1..].iter().take_while(|&&b| !matches!(b, b';' | b'{' | b'}')).count();
        if len > 0 {
            has_base = true;
            i += 1 + len;
        }
    }
    (code.get(i) == Some(&b'{')).then_some((keyword, has_base, i + 1))
}

/// `^[ \t]*#[ \t]*define[ \t]+interface[ \t]+struct\b`, multiline.
fn has_interface_alias(code: &[u8]) -> bool {
    let blanks = |i: usize| code[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    (0..code.len()).filter(|&at| is_line_start(code, at)).any(|at| {
        let mut i = at + blanks(at);
        let mut take = |word: &[u8], spaced: bool| {
            let ok = code[i..].starts_with(word) && (!spaced || blanks(i + word.len()) > 0);
            i += word.len() + if ok { blanks(i + word.len()) } else { 0 };
            ok
        };
        take(b"#", false) && take(b"define", true) && take(b"interface", true) && take(b"struct", false)
            && code.get(i).is_none_or(|&b| !is_word(b))
    })
}

/// The directive lines with their `\` continuations as NUL units (`^[ \t]*#(?:\\\r?\n|[^\r\n])*`, multiline).
fn mask_directives(code: &mut [u8]) {
    let mut at = 0;
    while at < code.len() {
        let lead = code[at..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        if !is_line_start(code, at) || code.get(at + lead) != Some(&b'#') {
            at += 1;
            continue;
        }
        let mut i = at + lead;
        while i < code.len() && code[i] != b'\r' && code[i] != b'\n' {
            i += if code[i] == b'\\' && code[i + 1..].starts_with(b"\r\n") {
                3
            } else if code[i] == b'\\' && code.get(i + 1) == Some(&b'\n') {
                2
            } else {
                1
            };
        }
        let end = i.min(code.len());
        code[at..end].iter_mut().filter(|b| **b != b'\r' && **b != b'\n').for_each(|b| *b = 0);
        at = i.max(at + 1);
    }
}

/// `\bword\b` in `text`.
fn contains_word(text: &[u8], word: &[u8]) -> bool {
    (0..text.len()).any(|i| {
        text[i..].starts_with(word)
            && (i == 0 || !is_word(text[i - 1]))
            && text.get(i + word.len()).is_none_or(|&b| !is_word(b))
    })
}
