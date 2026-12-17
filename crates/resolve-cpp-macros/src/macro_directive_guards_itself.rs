//! `macro_directive_guards_itself`: whether a conditional opens the include-guard idiom.

use std::sync::LazyLock;

use regex::Regex;

use resolve_cpp_syntax::JS_SPACE_CLASS;
use shared_text::is_js_whitespace as is_js_space;

/// `!defined(X)` or `!defined X` (fork cpp-macro-visibility.ts:238, JavaScript's `\s` and ASCII `\w`).
static NOT_DEFINED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(r"^{JS_SPACE_CLASS}*!{JS_SPACE_CLASS}*defined{JS_SPACE_CLASS}*(?:\({JS_SPACE_CLASS}*([A-Za-z0-9_]+){JS_SPACE_CLASS}*\)|([A-Za-z0-9_]+)){JS_SPACE_CLASS}*$")).ok()
});

/// `#define NAME` with only whitespace after it, or `#define NAME(`: the fork's per-name pattern (:243) with the name
/// captured, which matches the same lines since a name is followed by no word character in either form.
static DEFINES: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(&format!(r"^{JS_SPACE_CLASS}*#{JS_SPACE_CLASS}*define{JS_SPACE_CLASS}+([A-Za-z0-9_]+)(?:{JS_SPACE_CLASS}*$|\()")).ok());

/// Whether the conditional `op` with `expression` at `lines[index]` is `#ifndef X` or `#if !defined(X)` whose next
/// directive defines `X` with no value (fork `guardsItself`, cpp-macro-visibility.ts:225-246): the first inclusion
/// of a guarded header, or a fallback function-like macro, whose body is active. A default value
/// (`#define ENABLE_X 0`) is a flag the build may override, so it is not one.
pub(crate) fn macro_directive_guards_itself(lines: &[String], index: usize, op: &str, expression: &str) -> bool {
    let name = if op == "ifndef" {
        Some(expression.trim_matches(is_js_space))
    } else {
        NOT_DEFINED
            .as_ref()
            .and_then(|re| re.captures(expression))
            .and_then(|c| c.get(1).or(c.get(2)))
            .map(|m| m.as_str())
    };
    let Some(name) = name else {
        return false;
    };
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return false;
    }
    let Some(next) = lines
        .iter()
        .skip(index + 1)
        .find(|text| text.trim_start_matches(is_js_space).starts_with('#'))
    else {
        return false;
    };
    DEFINES
        .as_ref()
        .and_then(|re| re.captures(next))
        .is_some_and(|c| &c[1] == name)
}
