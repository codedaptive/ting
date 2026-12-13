//! A route closure's distinct calls, preserving receiver paths and discovery order.

use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

/// A call `receiver.path.name(`: group 1 the receiver path with its dots, group 2 the called name.
static CALL: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"((?:[A-Za-z_][A-Za-z0-9_]*\s*[?!]?\.\s*)*)([A-Za-z_][A-Za-z0-9_]*)\s*\(")
});

fn bare_non_call(callee: &str, before: &str) -> bool {
    const NOT_CALLS: &[&str] = &[
        "if", "guard", "switch", "while", "for", "return", "catch", "case", "in", "try", "await",
        "throw", "some", "any",
    ];
    NOT_CALLS.contains(&callee)
        || matches!(before.trim_end().chars().next_back(), Some('.' | ')' | ']'))
}

pub(crate) fn closure_call_names(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let Ok(pattern) = CALL.as_ref() else {
        return out;
    };
    for capture in pattern.captures_iter(body) {
        let Some(matched) = capture.get(0) else {
            continue;
        };
        let receiver: String = capture[1]
            .chars()
            .filter(|ch| !ch.is_whitespace() && !matches!(ch, '?' | '!'))
            .collect();
        let receiver = receiver.trim_end_matches('.');
        if receiver.is_empty() && bare_non_call(&capture[2], &body[..matched.start()]) {
            continue;
        }
        let name = if receiver.is_empty() {
            capture[2].to_string()
        } else {
            format!("{receiver}.{}", &capture[2])
        };
        if seen.insert(name.clone()) {
            out.push(name);
        }
    }
    out
}
