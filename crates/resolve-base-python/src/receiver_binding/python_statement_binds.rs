//! Whether one Python statement binds a name other than by an import.

use std::sync::LazyLock;

use ::regex::Regex;

use super::python_top_level_parts;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_python_text::is_python_word_char;
use resolve_base_python_text::{python_assign_targets, python_bracket_depth, python_target_binds};

// The fork's patterns (name-matcher.ts:952-992), JavaScript's ASCII `\w` and `\b` as `[A-Za-z0-9_]`, `(?-u:\b)`.
/// Fork `^(?:async\s+)?for\s+([\s\S]+?)\s+in\b`.
static LOOP: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:async\s+)?for\s+((?s:.+?))\s+in(?-u:\b)").ok());
/// Fork `\bas\s+(\([^)]*\)|[\w.]+)`.
static AS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)as\s+(\([^)]*\)|[A-Za-z0-9_.]+)").ok());
/// Fork `^del\s+([\s\S]+)$`.
static DEL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^del\s+((?s:.+))$").ok());
/// Fork `^case\b([\s\S]*)$`.
static CASE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^case(?-u:\b)((?s:.*))$").ok());
/// Fork `\bif\b[\s\S]*$`: a `case` guard, dropped from the pattern.
static GUARD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)if(?-u:\b)(?s:.*)$").ok());

/// Whether the statement `statement` (strings blanked, trimmed) binds `name` other than by an import (fork
/// `pythonStatementBinds`, name-matcher.ts:952-965): an assignment target binding it (`python_target_binds`), a
/// bare annotation `name: T`, a `for` target, an `as` target (`with`, `except`, `case`), the walrus `name :=` (not
/// after `.` or a word character), a `del` target, or a `case` pattern capturing it.
pub fn python_statement_binds(statement: &str, name: &str) -> bool {
    if python_assign_targets(statement).iter().any(|t| python_target_binds(t, name)) {
        return true;
    }
    let annotation = cached_regex(&format!(r"^{}\s*:", ::regex::escape(name)))
        .and_then(|re| re.find(statement))
        .is_some_and(|m| !statement[m.end()..].starts_with('='));
    if annotation {
        return true;
    }
    let target = |re: &LazyLock<Option<Regex>>| {
        re.as_ref()
            .and_then(|re| re.captures(statement))
            .and_then(|c| c.get(1))
            .map(|m| m.as_str())
    };
    if target(&LOOP).is_some_and(|t| python_target_binds(t, name)) {
        return true;
    }
    let as_binds = AS.as_ref().is_some_and(|re| {
        re.captures_iter(statement)
            .any(|c| python_target_binds(&c[1], name))
    });
    if as_binds || bare_ends(statement, name).into_iter().any(|end| statement[end..].trim_start().starts_with(":=")) {
        return true;
    }
    if target(&DEL).is_some_and(|t| python_top_level_parts(t).iter().any(|p| python_target_binds(p, name))) {
        return true;
    }
    case_captures(statement, name)
}

/// Whether a `case` clause's pattern captures `name` (fork `pythonCaseCaptures`, name-matcher.ts:973-992): written
/// bare in the pattern before its top-level `:` and any `if` guard, not as a value pattern's dotted part
/// (`other.MODE`), a class pattern's class (`other(…)`) or a keyword pattern's attribute (`Point(other=1)`).
/// `case = 1` assigns a variable named `case`.
fn case_captures(statement: &str, name: &str) -> bool {
    let Some(rest) = CASE.as_ref().and_then(|re| re.captures(statement)).and_then(|c| c.get(1)) else {
        return false;
    };
    if !python_assign_targets(statement).is_empty() {
        return false;
    }
    let rest = rest.as_str();
    let mut depth = 0;
    let Some(end) = rest.char_indices().find_map(|(i, c)| {
        let top = depth == 0;
        depth = python_bracket_depth(c, depth);
        (c == ':' && top).then_some(i)
    }) else {
        return false;
    };
    let pattern = GUARD
        .as_ref()
        .map_or(rest[..end].to_string(), |re| re.replace(&rest[..end], "").into_owned());
    bare_ends(&pattern, name).into_iter().any(|at| {
        let after = pattern[at..].trim_start();
        !(after.starts_with(['.', '(']) || (after.starts_with('=') && !after.starts_with("==")))
    })
}

/// The end of each place `name` (a Python identifier) is written bare in `text`: not after `.` or a word character,
/// not followed by a word character (the fork's `(?<![.\w])name\b`, `\w` ASCII: `is_python_word_char`).
fn bare_ends(text: &str, name: &str) -> Vec<usize> {
    text.match_indices(name)
        .filter_map(|(at, _)| {
            let end = at + name.len();
            let before = text[..at].chars().next_back();
            let after = text[end..].chars().next();
            let bare = !name.is_empty()
                && !before.is_some_and(|c| is_python_word_char(c) || c == '.')
                && !after.is_some_and(is_python_word_char);
            bare.then_some(end)
        })
        .collect()
}
