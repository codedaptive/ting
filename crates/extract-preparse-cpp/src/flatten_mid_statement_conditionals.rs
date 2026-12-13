//! `flatten_mid_statement_conditionals`: the fork's `flattenMidStatementConditionals`.

use super::leaves_statement_open;
use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_trim;
use ::source_files::js::js_view;
use ::source_files::js::line_ranges;
use ::source_files::js::strip_line_comment;

/// Open up a preprocessor conditional that stands in the middle of a declaration or expression (a constructor's
/// initializer list, between a template head and its function, inside an argument list): where the code before the
/// `#if` has not ended a statement (`;`, `{`, `}`, a label's `:`, a comment's end, an access specifier, a
/// statement macro written without its `;`), its directive lines are blanked and so is every branch after the
/// first: one consistent configuration, newlines and `\r` kept. A conditional between whole declarations stays.
pub(crate) fn flatten_mid_statement_conditionals(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if !units.contains(&u16::from(b'#')) {
        return out;
    }
    let view = js_view(units);
    let ranges = line_ranges(&view);
    let mut blank = |i: usize| {
        let (s, e) = ranges[i];
        out[s..e].iter_mut().filter(|u| **u != u16::from(b'\r')).for_each(|u| *u = u16::from(b' '));
    };
    let mut last_code: Vec<u8> = Vec::new();
    let (mut in_block_comment, mut region, mut skip_from, mut continued) = (false, 0usize, 0usize, false);
    for (i, &(s, e)) in ranges.iter().enumerate() {
        let line = &view[s..e];
        if continued {
            continued = ends_with_backslash(line);
            continue;
        }
        if let (Some(d), false) = (directive(line), in_block_comment) {
            if ends_with_backslash(line) {
                continued = true;
                if region == 0 {
                    continue;
                }
            }
            let opens = d.starts_with(b"if");
            if region == 0 {
                if !(opens && !last_code.is_empty() && leaves_statement_open(&last_code)) {
                    continue;
                }
                region = 1;
                blank(i);
                continue;
            }
            if opens {
                region += 1;
            } else if (d == b"else" || d == b"elif") && skip_from == 0 {
                skip_from = region;
            } else if d == b"endif" {
                if skip_from == region {
                    skip_from = 0;
                }
                region -= 1;
            }
            let conditional: &[&[u8]] = &[b"if", b"ifdef", b"ifndef", b"else", b"elif", b"elifdef", b"elifndef", b"endif"];
            if conditional.contains(&d) {
                blank(i);
            }
            continue;
        }
        if region > 0 && skip_from > 0 {
            if !js_trim(line).is_empty() {
                blank(i);
            }
            continue;
        }
        let trimmed = js_trim(&strip_block_comments(strip_line_comment(line))).to_vec();
        if in_block_comment {
            if line.windows(2).any(|w| w == b"*/") {
                in_block_comment = false;
            }
            continue;
        }
        if opens_unclosed_comment(strip_line_comment(line)) {
            in_block_comment = true;
            let before = trimmed.windows(2).position(|w| w == b"/*").map_or(&trimmed[..], |k| &trimmed[..k]);
            let before = js_trim(before);
            if !before.is_empty() {
                last_code = before.to_vec();
            }
            continue;
        }
        if !trimmed.is_empty() {
            last_code = trimmed;
        }
    }
    out
}

/// `^[ \t]*#[ \t]*(\w+)`: the directive's name.
fn directive(line: &[u8]) -> Option<&[u8]> {
    let mut i = line.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    if line.get(i) != Some(&b'#') {
        return None;
    }
    i += 1 + line[i + 1..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let len = line[i..].iter().take_while(|&&b| is_word(b)).count();
    (len > 0).then(|| &line[i..i + len])
}

/// `/\\\s*$/`.
fn ends_with_backslash(line: &[u8]) -> bool {
    let trailing = line.iter().rev().take_while(|&&b| is_js_space(b)).count();
    line[..line.len() - trailing].ends_with(b"\\")
}

/// `.replace(/\/\*.*?\*\//g, '')` (`.` stops at `\r`).
fn strip_block_comments(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if text[i..].starts_with(b"/*") {
            let body = &text[i + 2..];
            let stop = body.iter().position(|&b| b == b'\r' || b == b'\n').unwrap_or(body.len());
            if let Some(k) = body[..stop].windows(2).position(|w| w == b"*/") {
                i += 2 + k + 2;
                continue;
            }
        }
        out.push(text[i]);
        i += 1;
    }
    out
}

/// `/\/\*(?!.*\*\/)/`: a `/*` with no `*/` after it on the line.
fn opens_unclosed_comment(text: &[u8]) -> bool {
    (0..text.len()).any(|i| {
        text[i..].starts_with(b"/*") && {
            let body = &text[i + 2..];
            let stop = body.iter().position(|&b| b == b'\r' || b == b'\n').unwrap_or(body.len());
            !body[..stop].windows(2).any(|w| w == b"*/")
        }
    })
}
