//! `blank_lone_macro_lines`: the fork's `blankLoneMacroLines`, under a language's `LoneMacroRules`.

use super::first_code_char_after;
use super::LoneMacroRules;
use ::source_model::js::js_trim;
use ::source_model::js::js_view;
use ::source_model::js::line_ranges;

/// Blank a macro that is the only token on its line (`FMT_BEGIN_NAMESPACE`, `Q_OBJECT`, `G_BEGIN_DECLS`): a bare
/// identifier is no statement or declaration, so tree-sitter errors at each one. All of: the line is one ALL-CAPS
/// token of at least four units with a `_`, a same-line comment allowed after it; the previous code line does not
/// end in a continuation (`=`, an operator, `,`, `(`, `?`, `:`, `\`), a directive, a comment or a template head
/// aside; and the next code starts with a letter or one of `rules.next_code` (C's: `_`, `#`, `{`, `}`, `~`), or the
/// file ends. Under `rules.keeps_sole_statement`, a macro below a line ending `{` and above code starting `}` stays.
pub fn blank_lone_macro_lines(units: &[u16], rules: &LoneMacroRules) -> Vec<u16> {
    // The view is blanked along with the output: a blanked line reads as empty to the lines after it, as the
    // fork's `lines` array does.
    let mut view = js_view(units);
    let ranges = line_ranges(&view);
    let mut out = units.to_vec();
    if !ranges.iter().any(|&(s, e)| bare_macro_line(&view[s..e])) {
        return out;
    }
    let content = |l: &[u8]| js_trim(l.strip_suffix(b"\r").unwrap_or(l)).to_vec();
    for i in 0..ranges.len() {
        let (line_start, line_end) = ranges[i];
        let Some((start, end)) = lone_macro(&view[line_start..line_end]) else { continue };
        if !view[line_start + start..line_start + end].contains(&b'_') {
            continue;
        }
        let mut prev = i as isize - 1;
        while prev >= 0 && content(&view[ranges[prev as usize].0..ranges[prev as usize].1]).is_empty() {
            prev -= 1;
        }
        let prev_text =
            if prev >= 0 { content(&view[ranges[prev as usize].0..ranges[prev as usize].1]) } else { Vec::new() };
        let prev_code = if prev_text.starts_with(b"//") || prev_text.starts_with(b"/*") || prev_text.starts_with(b"*") {
            Vec::new()
        } else {
            js_trim(&strip_comments(&prev_text)).to_vec()
        };
        let directive_ends = prev_code.starts_with(b"#") && !prev_code.ends_with(b"\\");
        let continues = prev_code.last().is_some_and(|b| b"=+-*/%&|^<>?:,(\\".contains(b));
        if !prev_code.is_empty() && !directive_ends && !template_head(&prev_code) && continues {
            continue;
        }
        let lines: Vec<&[u8]> = ranges[i + 1..].iter().map(|&(s, e)| &view[s..e]).collect();
        if !next_code_allows_blank(rules, &prev_code, first_code_char_after(&lines)) {
            continue;
        }
        for k in line_start + start..line_start + end {
            out[k] = u16::from(b' ');
            view[k] = b' ';
        }
    }
    out
}

/// The code after the macro (`first`, None at the end of the file) reads like what follows a lone macro in this
/// language, and the macro is not a body's sole statement the rules keep.
fn next_code_allows_blank(rules: &LoneMacroRules, prev_code: &[u8], first: Option<u8>) -> bool {
    if first.is_some_and(|first| !(first.is_ascii_alphabetic() || rules.next_code.contains(&first))) {
        return false;
    }
    !(rules.keeps_sole_statement && prev_code.ends_with(b"{") && first == Some(b'}'))
}

/// `^[ \t]*[A-Z][A-Z0-9_]{3,}[ \t]*\r?$`, the fork's quick test, on one line.
fn bare_macro_line(line: &[u8]) -> bool {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let s = line.iter().position(|&b| b != b' ' && b != b'\t').unwrap_or(line.len());
    let e = line.iter().rposition(|&b| b != b' ' && b != b'\t').map_or(s, |k| k + 1);
    caps_token(&line[s..e])
}

fn caps_token(t: &[u8]) -> bool {
    t.len() >= 4 && t[0].is_ascii_uppercase() && t.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// The fork's `LONE_MACRO_LINE_RE`: the macro's span when the line is the macro alone, then perhaps a comment.
fn lone_macro(line: &[u8]) -> Option<(usize, usize)> {
    let start = line.iter().position(|&b| b != b' ' && b != b'\t')?;
    let end = start + line[start..].iter().take_while(|&&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_').count();
    if !caps_token(&line[start..end]) {
        return None;
    }
    let rest = &line[end..];
    let rest = &rest[rest.iter().take_while(|&&b| b == b' ' || b == b'\t').count()..];
    let at_end = |t: &[u8]| t.is_empty() || t == b"\r";
    let line_comment = rest.starts_with(b"//") && !rest[..rest.len() - usize::from(rest.ends_with(b"\r"))].contains(&b'\r');
    let block_comment = rest.starts_with(b"/*")
        && (2..rest.len()).any(|k| {
            rest[k..].starts_with(b"*/")
                && !rest[2..k].contains(&b'\r')
                && at_end(&rest[k + 2..][rest[k + 2..].iter().take_while(|&&b| b == b' ' || b == b'\t').count()..])
        });
    (at_end(rest) || line_comment || block_comment).then_some((start, end))
}

/// `prevText.replace(/\/\*.*?\*\/|\/\/.*$/g, '')` on a line without line endings.
fn strip_comments(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if text[i..].starts_with(b"/*") {
            if let Some(k) = text[i + 2..].windows(2).position(|w| w == b"*/") {
                i += 2 + k + 2;
                continue;
            }
        }
        if text[i..].starts_with(b"//") {
            break;
        }
        out.push(text[i]);
        i += 1;
    }
    out
}

/// `/^template\s*</`.
fn template_head(code: &[u8]) -> bool {
    code.strip_prefix(b"template").is_some_and(|r| js_trim(r).first() == Some(&b'<'))
}
