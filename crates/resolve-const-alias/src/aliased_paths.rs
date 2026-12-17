//! `aliased_paths`: the dotted names an initializer hands on (4fdda779 const-alias-synthesizer.ts:151-154, with
//! `readTopLevel` :82-127 and `pathsIn` :129-143).
//!
//! Offsets are bytes where the fork counts UTF-16 units; every delimiter read is ASCII, so each slice stays on a char
//! boundary and the answers are the fork's. The fork's `\s` (in `trim`, `CAST_AT`, `NAME_PATH` and the `[\s?]` it
//! removes) is JavaScript's, read here with `is_js_space`; its `\w` and `\d` are ASCII, written as ASCII classes.

use std::sync::LazyLock;

use regex::Regex;

use resolve_framework_object_literal::{match_bracket, skip_js_space, skip_string};
use shared_text::is_js_whitespace as is_js_space;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// Words shaped like a name that bind nothing a value could hand on (fork :47).
const NOT_A_BINDING: [&str; 8] = ["true", "false", "null", "undefined", "this", "super", "NaN", "Infinity"];

/// How far a conditional may nest in its own arms before it is no alias a person wrote (fork :56).
const MAX_NESTING: usize = 8;

/// The fork's `NAME_PATH` (:49); `[[\s\x{FEFF}]&&[^\x{85}]]` is JavaScript's `\s`, as `is_js_space` reads it.
static NAME_PATH: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"^[A-Za-z_$][A-Za-z0-9_$]*(?:[[\s\x{FEFF}]&&[^\x{85}]]*\??\.[[\s\x{FEFF}]&&[^\x{85}]]*[A-Za-z_$][A-Za-z0-9_$]*)*$",
    )
});

mod operands;
use operands::{TopLevel, read_top_level, names_a_mock};

/// The fork's `pathsIn` (:129-143).
fn paths_in(code: &str, nesting: usize) -> Vec<String> {
    let text = code.trim_matches(is_js_space);
    if text.is_empty() || nesting > MAX_NESTING {
        return Vec::new();
    }
    match read_top_level(text) {
        None => Vec::new(),
        Some(TopLevel::Operands(operands)) => operands.iter().flat_map(|op| paths_in(op, nesting + 1)).collect(),
        Some(TopLevel::Cast(at)) if names_a_mock(&text[at..]) => Vec::new(),
        Some(TopLevel::Cast(at)) => paths_in(&text[..at], nesting + 1),
        Some(TopLevel::Plain) => plain_path(text, nesting),
    }
}

/// `pathsIn` past its operands and casts (fork :136-142): a trailing `!`, a whole paren, or the dotted name itself.
fn plain_path(text: &str, nesting: usize) -> Vec<String> {
    if let Some(inner) = text.strip_suffix('!') {
        return paths_in(inner, nesting + 1);
    }
    if text.starts_with('(') {
        return if match_bracket(text, 0) == Some(text.len() - 1) {
            paths_in(&text[1..text.len() - 1], nesting + 1)
        } else {
            Vec::new()
        };
    }
    if !NAME_PATH.as_ref().is_ok_and(|re| re.is_match(text)) {
        return Vec::new();
    }
    let path: String = text.chars().filter(|&c| c != '?' && !is_js_space(c)).collect();
    let root = path.split('.').next().unwrap_or_default();
    if NOT_A_BINDING.contains(&root) {
        Vec::new()
    } else {
        vec![path]
    }
}

/// The names an initializer hands on, dotted, each once in first-seen order: `a.b` for `a.b`, `a?.b`, `(a.b)` and
/// `a.b as F`, both arms of a conditional, every operand of `??` and `||`. A call, a `bind`, `new`, a literal, an
/// `&&` or a cast to a mock hands on no name it writes, and an arm that is one of those is left out (fork :145-154).
pub(crate) fn aliased_paths(initializer: &str) -> Vec<String> {
    let code = if initializer.contains("//") || initializer.contains("/*") {
        strip_comments_for_regex(initializer, CommentLang::TypeScript)
    } else {
        initializer.to_owned()
    };
    let mut seen = Vec::new();
    for path in paths_in(&code, 0) {
        if !seen.contains(&path) {
            seen.push(path);
        }
    }
    seen
}
