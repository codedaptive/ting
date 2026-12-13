//! `is_c_return_type_macro`: the fork's `isCReturnTypeMacro`.

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_trim;
use ::source_files::js::paren_group_end;
use ::source_files::js::strip_line_comment;
use ::source_files::js::word_end;

/// Whether the column-0 macro call at `line_start` (its arguments from the `(` at `open` to the `)` before `end`,
/// the next code at `next`) is the return type of the function declared right after it, not markup: its one
/// argument reads as a type (`char *`, `unsigned long`); only the function's declarator follows (a name, its
/// parameters, attributes, then `{` or `;`); and the line above leaves no declaration open (jemalloc writes the
/// type there, `size_t JEMALLOC_NOTHROW` over `JEMALLOC_ATTR(pure)`, and then the macro is the attribute it looks
/// like).
pub(crate) fn is_c_return_type_macro(source: &[u8], line_start: usize, open: usize, end: usize, next: usize) -> bool {
    let arg = &source[open + 1..end - 1];
    let arg = &arg[arg.iter().take_while(|&&b| is_js_space(b)).count()..];
    let type_like = arg.first().is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_')
        && arg.iter().all(|&b| is_word(b) || is_js_space(b) || b == b'*');
    if !type_like || !source.get(next).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
        return false;
    }
    let mut paren = word_end(source, next);
    while paren < source.len() && is_js_space(source[paren]) {
        paren += 1;
    }
    if source.get(paren) != Some(&b'(') {
        return false;
    }
    let mut depth = 0;
    let mut close = None;
    for (i, &c) in source.iter().enumerate().skip(paren) {
        match c {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(i);
                    break;
                }
            }
            b';' | b'{' | b'}' => return false,
            _ => {}
        }
    }
    let Some(close) = close else { return false };
    declarator_tail(source, close + 1) && !opens_c_declaration(source, line_start)
}

/// The fork's `C_DECLARATOR_TAIL_RE` at `i`: attributes (`__attribute__((…))`, an ALL-CAPS macro with or without
/// arguments), then `{` or `;`.
fn declarator_tail(source: &[u8], mut i: usize) -> bool {
    let skip = |mut i: usize| {
        while i < source.len() && is_js_space(source[i]) {
            i += 1;
        }
        i
    };
    loop {
        i = skip(i);
        if source[i..].starts_with(b"__attribute__") {
            let open = skip(i + 13);
            if let Some(end) = attribute_end(source, open) {
                i = end;
                continue;
            }
        }
        if source.get(i).is_some_and(u8::is_ascii_uppercase) {
            let word = word_end(source, i);
            let caps = source[i..word].iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
            if caps && source.get(word) != Some(&b'$') {
                let after = skip(word);
                i = paren_group_end(source, after, 2).unwrap_or(word);
                continue;
            }
        }
        return matches!(source.get(i), Some(b'{' | b';'));
    }
}

/// `\(\((?:[^()]|\([^()]*\))*\)\)` at `open`.
fn attribute_end(source: &[u8], open: usize) -> Option<usize> {
    if !source[open..].starts_with(b"((") {
        return None;
    }
    let inner = paren_group_end(source, open + 1, 2)?;
    (source.get(inner) == Some(&b')')).then_some(inner + 1)
}

/// The fork's `opensCDeclaration`: the line right above `line_start` ends in a type's last token.
fn opens_c_declaration(source: &[u8], line_start: usize) -> bool {
    if line_start == 0 {
        return false;
    }
    // `source.lastIndexOf('\n', lineStart - 2)`: a negative start searches index 0 alone.
    let search_end = line_start.saturating_sub(2).min(source.len() - 1);
    let from = source[..=search_end].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    // `slice(from, lineStart - 1)` is empty when `from` is past its end.
    let line = &source[from.min(line_start - 1)..line_start - 1];
    let line = js_trim(strip_line_comment(line));
    !line.is_empty() && line[0] != b'#' && line.last().is_some_and(|&b| is_word(b) || b == b'*')
}
