//! `go_signature`: the parameter lists and body of one Go `func`.

use crate::go_closing::go_closing;
use crate::go_window::go_window;
use resolve_go_packages::is_go_ident_byte;
use crate::is_go_type_keyword::is_go_type_keyword;
use crate::skip_go_blanks::skip_go_blanks;

/// The parameter lists of the `func` whose keyword ends at `at` (receiver, parameters, results) as the offsets inside
/// their parentheses, and the offset of its body's `{` (fork `goSignature`, `src/resolution/name-matcher.ts:
/// 3545-3592`). `None` for a function type, which has no body: its result ends at a `,`, `)`, `}`, `=`, `;` or the
/// line's end before any `{`.
pub(crate) fn go_signature(code: &str, at: usize) -> Option<(Vec<(usize, usize)>, usize)> {
    let bytes = code.as_bytes();
    let mut groups = Vec::new();
    let mut p = skip_go_blanks(bytes, at);
    // `func Name[T any](…)`, `func (r T) Name(…)`, or a literal / type `func(…)`.
    if bytes.get(p) != Some(&b'(') {
        if !name(code, &mut p) || !group(code, &mut p, &mut groups) {
            return None;
        }
    } else {
        group(code, &mut p, &mut groups);
        if name(code, &mut p) && !group(code, &mut p, &mut groups) {
            return None;
        }
    }
    if bytes.get(p) == Some(&b'(') {
        group(code, &mut p, &mut groups);
    }
    body_at(code, p).map(|body| (groups, body))
}

/// A `( … )` at `p`: records its inside and moves past it and the blanks after.
fn group(code: &str, p: &mut usize, groups: &mut Vec<(usize, usize)>) -> bool {
    if code.as_bytes().get(*p) != Some(&b'(') {
        return false;
    }
    let end = go_closing(code, *p);
    groups.push((*p + 1, end));
    *p = skip_go_blanks(code.as_bytes(), end + 1);
    true
}

/// A function name (not a type keyword) at `p`, with its type parameters, followed by `(`: moves to that `(`. The
/// name is read from at most 128 bytes, as the fork's window does.
fn name(code: &str, p: &mut usize) -> bool {
    let bytes = code.as_bytes();
    let window = go_window(code, *p, *p + 128).as_bytes();
    if !window.first().is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_') {
        return false;
    }
    let len = window.iter().take_while(|&&c| is_go_ident_byte(c)).count();
    if is_go_type_keyword(&code[*p..*p + len]) {
        return false;
    }
    let mut q = skip_go_blanks(bytes, *p + len);
    if bytes.get(q) == Some(&b'[') {
        q = go_closing(code, q) + 1;
    }
    q = skip_go_blanks(bytes, q);
    if bytes.get(q) != Some(&b'(') {
        return false;
    }
    *p = q;
    true
}

/// The body's `{` from `p` on, skipping a `struct{…}` / `interface{…}` result type's own brace.
fn body_at(code: &str, mut p: usize) -> Option<usize> {
    let bytes = code.as_bytes();
    let mut depth = 0i64;
    while p < bytes.len() {
        match bytes[p] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            b'{' if depth > 0 => {}
            b'{' => {
                let before = go_window(code, p.saturating_sub(12), p).trim_end();
                if !(before.ends_with("struct") || before.ends_with("interface")) {
                    return Some(p);
                }
                p = go_closing(code, p);
            }
            b'\n' | b',' | b';' | b'=' | b'}' if depth == 0 => return None,
            _ => {}
        }
        p += 1;
    }
    None
}
