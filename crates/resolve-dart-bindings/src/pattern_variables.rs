//! `pattern_variables`: the variables a pattern declares with `final` or `var`.

use crate::is_ident_start::is_ident_start;
use resolve_dart_lexer::is_word_char;
use resolve_dart_lexer::skip_space;
use crate::starts_free::starts_free;

/// Every pattern variable of `code` (fork `bindLocals`' second pattern, `dart-local-scope.ts:347-351`): `case
/// Foo(:final value)`, `if (x case final y?)`, `final Foo? x)`; not the type of `final Foo? x = …`. Each is the
/// offset of its `final` / `var` and the start and end of its name. The fork's pattern
/// `(?<![\w$.])(?:final|var)\s+(?:[\w$.]+\s*\??\s+)?([A-Za-z_$][\w$]*)(?=…)` is read by hand, as Rust's regex has no
/// lookaround: the typed form first, then the bare name, each name tried longest first.
pub(crate) fn pattern_variables(code: &[u8]) -> Vec<(usize, usize, usize)> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < code.len() {
        let Some((start, end)) = pattern_variable_at(code, at) else {
            at += 1;
            continue;
        };
        found.push((at, start, end));
        at = end;
    }
    found
}

/// The name of the pattern variable whose `final` / `var` starts at `at`.
fn pattern_variable_at(code: &[u8], at: usize) -> Option<(usize, usize)> {
    if !starts_free(code, at) {
        return None;
    }
    let keyword = [&b"final"[..], b"var"].into_iter().find(|k| code[at..].starts_with(k))?;
    let after = skip_space(code, at + keyword.len());
    if after == at + keyword.len() {
        return None;
    }
    let typed = name_after_type(code, after).and_then(|start| name_ending_a_pattern(code, start));
    typed.or_else(|| name_ending_a_pattern(code, after))
}

/// Where the name after a type starting at `from` starts: `[\w$.]+\s*\??\s+`.
fn name_after_type(code: &[u8], from: usize) -> Option<usize> {
    let type_end = from + code[from..].iter().take_while(|&&c| is_word_char(c) || c == b'.').count();
    if type_end == from {
        return None;
    }
    let blank = skip_space(code, type_end);
    if code.get(blank) == Some(&b'?') {
        let name = skip_space(code, blank + 1);
        return (name > blank + 1).then_some(name);
    }
    (blank > type_end).then_some(blank)
}

/// The name starting at `start`, longest first, that the fork's lookahead accepts after it.
fn name_ending_a_pattern(code: &[u8], start: usize) -> Option<(usize, usize)> {
    if !code.get(start).is_some_and(|&c| is_ident_start(c)) {
        return None;
    }
    let longest = start + code[start..].iter().take_while(|&&c| is_word_char(c)).count();
    (start + 1..=longest).rev().find(|&end| ends_a_pattern(code, end)).map(|end| (start, end))
}

/// The fork's `(?=\s*(?:[)\]},:]|\?(?!\s*[\w$])|=>|\bwhen\b|&&|\|\|))` at `at`.
fn ends_a_pattern(code: &[u8], at: usize) -> bool {
    let next = skip_space(code, at);
    let rest = &code[next..];
    let is_regex_word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    match rest.first() {
        Some(b')' | b']' | b'}' | b',' | b':') => true,
        Some(b'?') => !code.get(skip_space(code, next + 1)).is_some_and(|&c| is_word_char(c)),
        _ => {
            let when = rest.starts_with(b"when")
                && !next.checked_sub(1).is_some_and(|p| is_regex_word(&code[p]))
                && !rest.get(4).is_some_and(is_regex_word);
            when || rest.starts_with(b"=>") || rest.starts_with(b"&&") || rest.starts_with(b"||")
        }
    }
}
