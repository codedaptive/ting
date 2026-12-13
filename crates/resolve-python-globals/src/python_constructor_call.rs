//! The class a Python value constructs, when the value is one constructor call.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::python::module_scope::python_code_bytes;

/// Fork `^((?:[A-Za-z_]\w*\.)*[A-Z]\w*)\s*\(` (name-matcher.ts:1462), `\w` ASCII as in JavaScript.
static CALLEE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^((?:[A-Za-z_][A-Za-z0-9_]*\.)*[A-Z][A-Za-z0-9_]*)\s*\(").ok());

/// The class `text` constructs when the whole (possibly multi-line) value is one call `Cls(…)` or `pkg.mod.Cls(…)`
/// (fork `pythonConstructorCall`, name-matcher.ts:1450-1476): the callee's last name starts upper-case, and after
/// its closing bracket only whitespace or `\` continuations follow. Parentheses wrapping the whole value are peeled
/// first (`(Cls())`). `None` for anything else: `Cls() if x else y`, `Cls() + Other()`, `make()`, an unclosed call.
pub(crate) fn python_constructor_call(text: &str) -> Option<String> {
    let text = peel_parentheses(text);
    let callee = CALLEE.as_ref()?.captures(text)?;
    let open = callee.get(0)?.end() - 1;
    let mut depth = 0i32;
    for (i, c) in python_code_bytes(&text[open..]) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    let rest = &text[open + i + 1..];
                    return rest
                        .chars()
                        .all(|c| c.is_whitespace() || c == '\\')
                        .then(|| callee[1].to_string());
                }
            }
            _ => {}
        }
    }
    None
}

/// `text` without the parentheses that wrap all of it, trimmed inside each; `text` as given when it does not start
/// with `(` once trimmed, so a leading space then fails the callee pattern as it does in the fork.
fn peel_parentheses(text: &str) -> &str {
    let mut out = text;
    let mut wrapped = text.trim();
    while wrapped.starts_with('(') {
        let mut depth = 0;
        let close = wrapped.bytes().position(|c| {
            match c {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => return false,
            }
            depth == 0
        });
        if close != Some(wrapped.len() - 1) {
            break;
        }
        wrapped = wrapped[1..wrapped.len() - 1].trim();
        out = wrapped;
    }
    out
}
