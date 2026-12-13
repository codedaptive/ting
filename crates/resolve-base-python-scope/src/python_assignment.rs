//! Splitting a Python statement at its assignment operators.

use super::{python_code_bytes, PythonAssignmentParts};

/// The operators that make `<op>=` an augmented assignment, the fork's `(?:\/\/|\*\*|>>|<<|[-+*/%&|^@])$`; the
/// two-character ones come first so `//=` cuts `//`, not `/`.
const AUGMENTED: [&str; 13] = [
    "//", "**", ">>", "<<", "-", "+", "*", "/", "%", "&", "|", "^", "@",
];

/// `text` split at its top-level `=` operators (fork `pythonAssignment`, name-matcher.ts:608-631); `None` when it
/// assigns nothing. An `=` inside brackets or a quoted string is no operator, nor is one of `==`, `!=`, `:=`
/// (the walrus), `<=` or `>=`; `<<=` and `>>=` are augmented assignments. An augmented operator is cut off its
/// target and marks the whole statement augmented.
pub fn python_assignment(text: &str) -> Option<PythonAssignmentParts> {
    let bytes = text.as_bytes();
    let mut targets = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let mut augmented = false;
    let mut skip = None;
    for (i, c) in python_code_bytes(text) {
        match c {
            _ if skip == Some(i) => {}
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'=' if depth == 0 => match operator_at(bytes, i) {
                Operator::Equality => skip = Some(i + 1),
                Operator::Comparison => {}
                Operator::Assign => {
                    let before = &text[start..i];
                    let op = AUGMENTED
                        .iter()
                        .find(|op| before.ends_with(**op))
                        .map_or(0, |op| op.len());
                    augmented |= op > 0;
                    targets.push(before[..before.len() - op].to_string());
                    start = i + 1;
                }
            },
            _ => {}
        }
    }
    (!targets.is_empty()).then(|| PythonAssignmentParts {
        targets,
        value: text[start..].to_string(),
        augmented,
    })
}

/// What the top-level `=` at `i` is.
enum Operator {
    /// The first `=` of `==`: the scan skips the second.
    Equality,
    /// The `=` of `!=`, `:=`, `<=` or `>=`.
    Comparison,
    /// An assignment, plain or augmented.
    Assign,
}

fn operator_at(bytes: &[u8], i: usize) -> Operator {
    let prev = |back: usize| i.checked_sub(back).map(|k| bytes[k]);
    if bytes.get(i + 1) == Some(&b'=') {
        return Operator::Equality;
    }
    match prev(1) {
        Some(b'!' | b':') => Operator::Comparison,
        // `<=` and `>=` compare; `<<=` and `>>=` (the same character twice) assign.
        Some(p @ (b'<' | b'>')) if prev(2) != Some(p) => Operator::Comparison,
        _ => Operator::Assign,
    }
}
