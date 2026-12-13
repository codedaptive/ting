//! `python_star_exports`: the names the string literals in a Python module's `__all__` give (fork
//! `pythonStarExports`, import-resolver.ts:1171-1207 at 4fdda779, without its per-context memo).

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use super::is_id_continue::JS_SPACE;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// The fork's `/^[ \t]*__all__\b[ \t]*(\.|\+=|=|:[^=\n]*=)?[ \t]*(.?)/gm`: the operator in group 1 (`.` for a method
/// call, `=`, `+=`, or an annotated `: T =`), the character after it in group 2. A line starts after `\n`, `\r`,
/// U+2028 or U+2029, and `.` stops at those, as in JavaScript; `\b` is ASCII, as JavaScript's is. A compile error
/// finds nothing.
static ALL: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"(?m)(?:^|[\r\x{2028}\x{2029}])[ \t]*__all__(?-u:\b)[ \t]*(\.|\+=|=|:[^=\n]*=)?[ \t]*([^\n\r\x{2028}\x{2029}]?)",
    )
});

/// A string literal holding one identifier (JavaScript's ASCII `\w`).
static LITERAL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"["']([A-Za-z_][A-Za-z0-9_]*)["']"#));

/// Text JavaScript's `trim` leaves empty.
static BLANK: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(&format!("^{JS_SPACE}*$")));

/// The names `from <module> import *` binds when `content` builds `__all__` from bracketed lists. Each `__all__`
/// statement is found on comment- and docstring-blanked text (so a docstring mention is ignored), and must assign
/// (`=`, `+=` or `: T =`) a `[` or `(` whose first closing bracket has nothing after it on its line. The identifier
/// string literals between the brackets are then read from the original `content`, so a commented-out entry counts
/// and a list mixing literals with names keeps its literals, as in the fork. Python would skip
/// the commented entry and would need the value of each name in a mixed list.
/// Every statement's literals join one set. `None` ("every public name") when `content` never names `__all__`, when
/// any statement is not such an assignment (`__all__.extend(...)`, `__all__ = base + [...]`), or when no literal is
/// found.
pub fn python_star_exports(content: &str) -> Option<HashSet<String>> {
    if !content.contains("__all__") {
        return None;
    }
    let (Ok(all), Ok(literal), Ok(blank)) = (&*ALL, &*LITERAL, &*BLANK) else {
        return None;
    };
    let code = strip_comments_for_regex(content, CommentLang::Python);
    let mut names = HashSet::new();
    for m in all.captures_iter(&code) {
        let assigns = m.get(1).is_some_and(|op| op.as_str() != ".");
        let closer = match &m[2] {
            "[" => ']',
            "(" => ')',
            _ => return None,
        };
        // The bracket is ASCII, so the match's last byte is where it opens.
        let open = m.get(0)?.end() - 1;
        let close = open + code[open..].find(closer)?;
        let line_end = code[close..].find('\n').map_or(code.len(), |at| close + at);
        if !assigns || !blank.is_match(&code[close + 1..line_end]) {
            return None;
        }
        // Blanking keeps byte offsets and leaves the brackets as they are, so both are char boundaries in `content`.
        let list = content.get(open..close)?;
        names.extend(literal.captures_iter(list).map(|lit| lit[1].to_string()));
    }
    (!names.is_empty()).then_some(names)
}
