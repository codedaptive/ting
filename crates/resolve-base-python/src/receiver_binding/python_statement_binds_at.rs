//! Whether a lambda or comprehension around a Python reference binds a name on its own statement.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use super::python_param_names;
use resolve_base_python_text::{python_blank_string_contents, python_target_binds};
use resolve_base_python_scope::{python_member_lines, python_statement_starts};

// The fork's patterns (name-matcher.ts:1000-1055), JavaScript's ASCII `\b` as `(?-u:\b)`.
static LAMBDA_OR_FOR: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)(?:lambda|for)(?-u:\b)").ok());
static LAMBDA: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)lambda(?-u:\b)").ok());
static FOR: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)for(?-u:\b)").ok());
/// Fork `^\s*([\s\S]+?)\s+in\b`: a comprehension's `for` targets.
static TARGETS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*((?s:.+?))\s+in(?-u:\b)").ok());

/// Whether `r` sits inside a lambda whose parameters, or a comprehension whose `for` targets, bind `name` on `r`'s
/// own statement (fork `pythonStatementBindsAt`, name-matcher.ts:1000-1055): `lambda other: other.update(1)`,
/// `[other.get() for other in items]`. The statement is its lines (strings blanked) joined with `\n`; `r` sits at
/// its column on its line, counted in bytes (the fork counts UTF-16 units; the two agree on ASCII lines). A lambda's
/// body runs from its `:` to the first comma or closing bracket of its own level; a comprehension's `for` binds
/// inside the innermost bracket pair around it, an unclosed bracket running to the statement's end.
pub fn python_statement_binds_at(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let lines = python_member_lines(&r.file_path, ctx);
    let starts = python_statement_starts(&r.file_path, ctx);
    let starts_at = |i: usize| starts.get(i).copied().unwrap_or(false);
    let Some(at) = (r.line as usize).checked_sub(1).filter(|&at| at < lines.len()) else {
        return false;
    };
    let first = (0..=at).rev().find(|&i| i == 0 || starts_at(i)).unwrap_or(0);
    let end = (at + 1..lines.len()).find(|&i| starts_at(i)).map_or(lines.len() - 1, |i| i - 1);
    let mut text = String::new();
    let mut offset = 0;
    for (i, line) in lines.iter().enumerate().take(end + 1).skip(first) {
        if i == at {
            offset = text.len() + r.column as usize;
        }
        text.push_str(&python_blank_string_contents(line));
        text.push('\n');
    }
    if !LAMBDA_OR_FOR.as_ref().is_some_and(|re| re.is_match(&text)) {
        return false;
    }
    in_binding_lambda(&text, offset, name) || in_binding_comprehension(&text, offset, name)
}

/// Whether `offset` sits in the body of a lambda in `text` whose parameters bind `name`.
fn in_binding_lambda(text: &str, offset: usize, name: &str) -> bool {
    let b = text.as_bytes();
    LAMBDA.as_ref().is_some_and(|re| {
        re.find_iter(text).any(|m| {
            let from = m.end();
            let Some(colon) = level_stop(b, from, |c| c == b':', true) else {
                return false;
            };
            if offset <= colon || !python_param_names(&text[from..colon]).iter().any(|p| p == name) {
                return false;
            }
            offset < level_stop(b, colon + 1, |c| c == b',', false).unwrap_or(b.len())
        })
    })
}

/// The first byte from `from` on at bracket depth 0 that `hit` accepts; a closing bracket of the starting level
/// ends the scan with `None` when `close_fails`, else is itself the answer.
fn level_stop(b: &[u8], from: usize, hit: impl Fn(u8) -> bool, close_fails: bool) -> Option<usize> {
    let mut depth = 0usize;
    for (i, &c) in b.iter().enumerate().skip(from) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth == 0 => return (!close_fails).then_some(i),
            b')' | b']' | b'}' => depth -= 1,
            _ if depth == 0 && hit(c) => return Some(i),
            _ => {}
        }
    }
    None
}

/// Whether `offset` sits inside the innermost bracket pair around a `for` in `text` whose targets bind `name`.
fn in_binding_comprehension(text: &str, offset: usize, name: &str) -> bool {
    let mut opens = Vec::new();
    let mut pairs = Vec::new();
    for (i, c) in text.bytes().enumerate() {
        match c {
            b'(' | b'[' | b'{' => opens.push(i),
            b')' | b']' | b'}' => {
                if let Some(o) = opens.pop() {
                    pairs.push((o, i));
                }
            }
            _ => {}
        }
    }
    pairs.extend(opens.into_iter().map(|o| (o, text.len())));
    FOR.as_ref().is_some_and(|re| {
        re.find_iter(text).any(|m| {
            let around = pairs
                .iter()
                .filter(|&&(o, c)| o < m.start() && c > m.start())
                .max_by_key(|&&(o, _)| o);
            let Some(&(_, close)) = around.filter(|&&(o, c)| offset > o && offset < c) else {
                return false;
            };
            TARGETS
                .as_ref()
                .and_then(|re| re.captures(&text[m.start() + 3..close]))
                .is_some_and(|t| python_target_binds(&t[1], name))
        })
    })
}
