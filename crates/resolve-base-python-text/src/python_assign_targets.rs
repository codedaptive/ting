//! The assignment targets of one Python statement.

use std::sync::LazyLock;

use ::regex::Regex;

use super::python_bracket_depth;

// The fork's patterns (name-matcher.ts:28097, :28111), JavaScript's ASCII `\b` as `(?-u:\b)`. The fork's
// look-ahead `:(?!=)` is checked by hand after the match.
static COMPOUND: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(?:el)?if|while|else|try|finally|except|with|for)(?-u:\b)[^:]*:").ok()
});
static LAMBDA: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)lambda(?-u:\b)").ok());

/// The assignment targets of one statement, strings already blanked (fork `pythonAssignTargets`,
/// name-matcher.ts:28096-28118): `a, (b, c) = …` gives `a, (b, c)`, `x: T = …` gives `x`, `x += …` gives `x`,
/// `a = b = …` gives `a` and `b`; a one-line compound header (`if c: x = …`) is dropped first. Only a `=` at bracket
/// depth 0 splits; `==`, `!=`, `<=`, `>=` and the walrus do not, and a segment holding `lambda` ends the scan.
pub fn python_assign_targets(statement: &str) -> Vec<String> {
    let stmt = &statement[compound_header_end(statement)..];
    let b = stmt.as_bytes();
    let mut targets = Vec::new();
    let (mut depth, mut from, mut i) = (0, 0, 0);
    while i < b.len() {
        depth = python_bracket_depth(char::from(b[i]), depth);
        if b[i] != b'=' || depth > 0 {
            i += 1;
            continue;
        }
        if b.get(i + 1) == Some(&b'=') {
            i += 2;
            continue;
        }
        if assigns_at(b, i) {
            let seg = &stmt[from..i];
            if LAMBDA.as_ref().is_some_and(|re| re.is_match(seg)) {
                break;
            }
            targets.push(strip_operator(seg).split(':').next().unwrap_or("").trim().to_string());
            from = i + 1;
        }
        i += 1;
    }
    targets
}

/// Where a one-line compound header (`if c:`) ends, 0 when there is none; a `:=` there is a walrus, no header end.
fn compound_header_end(statement: &str) -> usize {
    COMPOUND
        .as_ref()
        .and_then(|re| re.find(statement))
        .filter(|m| !statement[m.end()..].starts_with('='))
        .map_or(0, |m| m.end())
}

/// Whether the `=` at `i` assigns: not the second character of `!=`, `:=`, `<=` or `>=` (`<<=` and `>>=` assign).
fn assigns_at(b: &[u8], i: usize) -> bool {
    let prev = if i > 0 { b[i - 1] } else { 0 };
    let before_prev = if i > 1 { b[i - 2] } else { 0 };
    let compares = (prev == b'<' || prev == b'>') && before_prev != prev;
    prev != b'!' && prev != b':' && !compares
}

/// The fork's `replace(/(?:\*\*|\/\/|>>|<<|[-+*/%&|^@])$/, '')`: an augmented assignment's operator dropped.
fn strip_operator(seg: &str) -> &str {
    ["**", "//", ">>", "<<"]
        .iter()
        .find_map(|op| seg.strip_suffix(op))
        .or_else(|| seg.strip_suffix(['-', '+', '*', '/', '%', '&', '|', '^', '@']))
        .unwrap_or(seg)
}
