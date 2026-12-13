//! `collect_head_brackets`: the type parameters written around a declared name.

use super::collect_parameters::collect_parameters;
use super::declared_parameters::DeclaredParameters;
use super::name_index::name_index;

/// The parameters in `head` written after the declared name (`Foo<T>`, `f[A]`) and before it, detached from any type
/// name (`static <T> T max(`, `fun <T> f(`).
pub(super) fn collect_head_brackets(head: &str, name: &str, names: &mut DeclaredParameters) {
    let Some(at) = name_index(head, name) else {
        return;
    };
    let bytes = head.as_bytes();
    let mut open = at + name.len();
    while open < bytes.len() && (bytes[open] == b' ' || bytes[open] == b'\t') {
        open += 1;
    }
    if matches!(bytes.get(open), Some(b'<' | b'[')) {
        collect_parameters(head, open, names, false);
    }
    let before = &head[..at];
    for (i, &c) in before.as_bytes().iter().enumerate() {
        let detached = i == 0 || {
            let previous = before.as_bytes()[i - 1];
            previous.is_ascii_whitespace() || previous == b'(' || previous == b','
        };
        if c == b'<' && detached {
            collect_parameters(before, i, names, false);
        }
    }
}
