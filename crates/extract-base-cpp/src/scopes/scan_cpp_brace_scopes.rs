//! `scan_cpp_brace_scopes`: the fork's `scanCppBraceScopes` (`languages/cpp-brace-scopes.ts`).

use std::collections::{HashMap, HashSet};

use super::super::text::{block_comment_end, is_raw_string_prefix, line_comment_end, raw_string_end};
use super::{directive_end, is_scan_blank, namespace_head, number_end, quoted_end, scope_word_end, CppBraceScopes};
use ::source_files::js::js_view;

/// A raw string's delimiter for this scanner: up to 16 printable ASCII units but `"`, `(`, `)` and `\`
/// (`/^[!#-'*-[\]-~]{0,16}$/`).
fn delimiter_ok(d: &[u8]) -> bool {
    d.len() <= 16
        && d.iter()
            .all(|&c| matches!(c, b'!' | b'#'..=b'\'' | b'*'..=b'[' | b']'..=b'~'))
}

/// The braces and namespaces of `units` (a C++ file as the parser saw it, after preParse), or None when its braces
/// don't balance. The scan skips comments, string and character literals (raw strings and digit separators too) and
/// preprocessor lines. Each branch of an `#if` is read from the braces open at the `#if`, and the scan goes on after
/// `#endif` with the first branch's, so `#if A` `struct X : B {` `#else` `struct X {` `#endif` opens one scope.
pub fn scan_cpp_brace_scopes(units: &[u16]) -> Option<CppBraceScopes> {
    let view = js_view(units);
    let n = view.len();
    let mut closes: HashMap<usize, usize> = HashMap::new();
    let mut open: Vec<usize> = Vec::new();
    // Per `#if` group: the braces open at the `#if`, and those open after its first branch.
    let mut branches: Vec<(Vec<usize>, Option<Vec<usize>>)> = Vec::new();
    let mut named: Vec<(usize, String)> = Vec::new();
    let mut namespace_braces: HashSet<usize> = HashSet::new();
    let mut pending: Option<(String, usize)> = None;
    let mut balanced = true;
    let mut line_start = true;
    let mut last_word: Option<(usize, usize)> = None;
    // Past a byte-order mark, so line 1 can be a directive.
    let mut i = usize::from(units.first() == Some(&0xFEFF));
    while i < n {
        let c = view[i];
        if c == b'\n' {
            line_start = true;
            i += 1;
            continue;
        }
        if is_scan_blank(c) {
            i += 1;
            continue;
        }
        if c == b'/' && view.get(i + 1) == Some(&b'/') {
            i = line_comment_end(&view, i + 2);
            continue;
        }
        if c == b'/' && view.get(i + 1) == Some(&b'*') {
            i = block_comment_end(&view, i + 2);
            continue;
        }
        if c == b'#' && line_start {
            let (directive, end) = directive_end(&view, i);
            match directive {
                b"if" | b"ifdef" | b"ifndef" => branches.push((open.clone(), None)),
                b"else" | b"elif" | b"elifdef" | b"elifndef" => {
                    if let Some(group) = branches.last_mut() {
                        if group.1.is_none() {
                            group.1 = Some(open.clone());
                        }
                        open = group.0.clone();
                    }
                }
                b"endif" => {
                    if let Some((_, Some(after_first))) = branches.pop() {
                        open = after_first;
                    }
                }
                _ => {}
            }
            i = end;
            continue;
        }
        line_start = false;
        if c == b'"' {
            // A raw string's prefix is the word that ends right at the quote.
            let raw = last_word.filter(|&(s, e)| e == i && i - s <= 3 && is_raw_string_prefix(&view[s..i]));
            if let Some(end) = raw.and_then(|_| raw_string_end(units, &view, i, delimiter_ok)) {
                i = end;
                continue;
            }
            i = quoted_end(&view, i);
            continue;
        }
        if c == b'\'' {
            i = quoted_end(&view, i);
            continue;
        }
        if c.is_ascii_digit() || (c == b'.' && view.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            let end = number_end(&view, i);
            last_word = Some((i, end));
            i = end;
            continue;
        }
        if let Some(end) = scope_word_end(&view, i) {
            last_word = Some((i, end));
            if &view[i..end] == b"namespace" {
                if let Some(head) = namespace_head(units, &view, end) {
                    pending = Some(head);
                }
            }
            i = end;
            continue;
        }
        if c == b'{' {
            open.push(i);
            if let Some((name, _)) = pending.take_if(|p| p.1 == i) {
                if !name.is_empty() {
                    named.push((i, name));
                }
                namespace_braces.insert(i);
            }
        } else if c == b'}' {
            match open.pop() {
                None => balanced = false,
                Some(from) => {
                    closes.entry(from).or_insert(i);
                }
            }
        }
        i += 1;
    }
    if !balanced || !open.is_empty() {
        return None;
    }
    Some(CppBraceScopes::new(&view, closes, named, &namespace_braces))
}
