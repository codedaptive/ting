//! `cpp_type_segments`: the `::` segments of a written C++ type name.

use std::sync::LazyLock;

use crate::is_cpp_identifier::is_cpp_identifier;
use shared_text::is_js_whitespace as is_js_space;
use regex::Regex;

/// The keywords a written type may carry around its name, each read as a space (fork `readCppTypeName`,
/// cpp-type-aliases.ts:103). `\b` is ASCII, as JavaScript's is.
static KEYWORDS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)(?:const|volatile|mutable|typename|template|class|struct|union|enum)(?-u:\b)",
    )
    .ok()
});

/// `raw` with its keywords, `&` and `*` read as spaces (the fork's first `replace`s in `readCppTypeName`,
/// cpp-type-aliases.ts:103).
fn plain_text(raw: &str) -> Option<String> {
    Some(KEYWORDS.as_ref()?.replace_all(raw, " ").replace(['&', '*'], " "))
}

/// `text` cut at each `::` outside template arguments, each piece trimmed and its template arguments dropped. A `<`
/// or `>` inside parentheses in template arguments compares (`Bits<(N > 8)>`).
fn top_level_parts(text: &str) -> Vec<String> {
    let (mut parts, mut part) = (Vec::new(), String::new());
    let (mut depth, mut parens) = (0usize, 0usize);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '(' if depth > 0 => parens += 1,
            ')' if depth > 0 => parens = parens.saturating_sub(1),
            _ if parens > 0 => {}
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth > 0 => {}
            ':' if chars.peek() == Some(&':') => {
                chars.next();
                parts.push(std::mem::take(&mut part).trim_matches(is_js_space).to_owned());
            }
            _ => part.push(c),
        }
    }
    parts.push(part.trim_matches(is_js_space).to_owned());
    parts
}

/// The `::` segments of `raw` with its keywords, `&`, `*` and template arguments dropped, and whether it is written
/// from the global scope: `(["ns", "Foo"], false)` for `const ns::Foo<T>&`, `(["Foo"], true)` for `::Foo`. None when
/// what is written is not a plain, possibly qualified, type name: a segment outside `[A-Za-z_][A-Za-z0-9_]*` (fork
/// `cppTypeSegments` and `readCppTypeName`, cpp-type-aliases.ts:87-131, :152).
pub fn cpp_type_segments(raw: &str) -> Option<(Vec<String>, bool)> {
    let mut parts = top_level_parts(&plain_text(raw)?);
    let global = parts[0].is_empty();
    if global {
        parts.remove(0);
    }
    (!parts.is_empty() && parts.iter().all(|p| is_cpp_identifier(p))).then_some((parts, global))
}
