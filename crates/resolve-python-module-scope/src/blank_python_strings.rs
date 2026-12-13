//! Blanking the contents of single-line Python strings.

use std::sync::LazyLock;

use ::regex::Regex;

/// The fork's `(['"])(?:\\.|(?!\1)[^\\\n])*\1` (name-matcher.ts:1250). Rust's regex has neither the backreference
/// nor the look-ahead, so the two quote forms are written out, each refusing its own quote inside. JavaScript's `.`
/// stops at `\n`, `\r`, U+2028 and U+2029, so an escape takes any character but those.
static STRING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"'(?:\\[^\n\r\u{2028}\u{2029}]|[^\\\n'])*'|"(?:\\[^\n\r\u{2028}\u{2029}]|[^\\\n"])*""#,
    )
    .ok()
});

/// `text` with the contents of each single-line string literal replaced by spaces, its quotes kept (fork
/// `blankPythonStrings`, name-matcher.ts:1249-1251); triple-quoted strings are already blanked by the comment
/// stripper. A string keeps the fork's length: one space per UTF-16 unit of its contents, as JavaScript counts.
pub(crate) fn blank_python_strings(text: &str) -> String {
    let Some(string) = STRING.as_ref() else {
        return text.to_string();
    };
    string
        .replace_all(text, |c: &::regex::Captures<'_>| {
            let literal = &c[0];
            let quote = &literal[..1];
            let inner = literal[1..literal.len() - 1].encode_utf16().count();
            format!("{quote}{}{quote}", " ".repeat(inner))
        })
        .into_owned()
}
