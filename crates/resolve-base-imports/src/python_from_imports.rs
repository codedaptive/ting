//! `python_from_imports`: the `from X import ...` statements of Python text (fork `pythonFromImports`,
//! import-resolver.ts:2251-2273 at 4fdda779).

use std::sync::LazyLock;
use regex::Regex;
use super::is_id_continue::JS_SPACE;

/// A statement: `source` in group 1, the list in group 2: a parenthesised list across lines, or else text that runs
/// until a `\n`, a `;`, or a backslash that does not start a `\`-newline continuation (`\` then an optional `\r`
/// then `\n`), as the fork's class does; that list runs on across a lone `\r`, U+2028 and U+2029. A line starts
/// after `\n`, `\r`, U+2028 or U+2029, JavaScript's line terminators; the separator is consumed before `from`, which
/// is harmless since only the groups are read.
static FROM: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"(?m)(?:^|[\r\x{2028}\x{2029}])[ \t]*from[ \t]+(\.*[A-Za-z0-9_.]*)[ \t]+import[ \t]*(\([^)]*\)|(?:[^\n\\;]|\\\r?\n)+)",
    )
});

/// One list item, trimmed of JavaScript whitespace: `*` in group 1, or a name in group 2 with its alias in group 3.
static ITEM: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{s}*(?:(\*)|([A-Za-z0-9_]+)(?:{s}+as{s}+([A-Za-z0-9_]+))?){s}*$",
        s = JS_SPACE
    ))
});

static CONTINUATION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\\\r?\n"));

/// The `from X import ...` statements of `code` that start a line, in source order. A statement with an empty source
/// is skipped; a list item that is neither `*` nor `name` / `name as alias` is dropped (a dotted name, say). If any of
/// the patterns fails to compile, the call finds nothing.
pub(super) fn python_from_imports(code: &str) -> Vec<PythonFromImport> {
    let (Ok(from_re), Ok(item_re), Ok(continuation_re)) = (&*FROM, &*ITEM, &*CONTINUATION) else {
        return Vec::new();
    };
    from_re
        .captures_iter(code)
        .filter(|m| !m[1].is_empty())
        .map(|m| {
            let raw = &m[2];
            let raw = raw.strip_prefix('(').unwrap_or(raw);
            let raw = raw.strip_suffix(')').unwrap_or(raw);
            let list = continuation_re.replace_all(raw, " ");
            let mut statement = PythonFromImport {
                source: m[1].to_string(),
                names: Vec::new(),
                star: false,
            };
            for item in list.split(',').filter_map(|raw| item_re.captures(raw)) {
                match item.get(2) {
                    None => statement.star = true,
                    Some(name) => {
                        let alias = item.get(3).unwrap_or(name);
                        statement
                            .names
                            .push((name.as_str().to_string(), alias.as_str().to_string()));
                    }
                }
            }
            statement
        })
        .collect()
}

/// One `from <source> import <list>` statement.
pub(super) struct PythonFromImport {
    /// The module as written: relative dots then the dotted path (`..pkg.impl`, `.`).
    pub(super) source: String,
    /// Each plain name in the list as (name, alias); the alias is the name when there is no `as`.
    pub(super) names: Vec<(String, String)>,
    /// The list holds `*`.
    pub(super) star: bool,
}
