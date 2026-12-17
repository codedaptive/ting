//! `python_from_imports`: the names a Python file's `from X import ...` lines bind, and their modules.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use resolve_base_python_text::is_python_word_char;

// Fork `name-matcher.ts:4900`, JavaScript's ASCII `\w` written out. A compile error finds nothing.
static FROM_IMPORT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*from\s+([A-Za-z0-9_.]+)\s+import\s+(\([^)]*\)|[^\n#]+)"));

/// Each name a `from <module> import ...` line of `text` binds, mapped to `<module>` (fork `pythonFromImports`,
/// `name-matcher.ts:4889-4908`): an aliased item binds its alias (`y as z` binds `z`), a parenthesized list may span
/// lines, and `*` binds nothing. `text` is the file as read, comments included, as the fork reads it. A later line
/// binding the same name wins.
pub(crate) fn python_from_imports(text: &str) -> HashMap<String, String> {
    let mut names = HashMap::new();
    let Ok(from_import) = &*FROM_IMPORT else {
        return names;
    };
    for m in from_import.captures_iter(text) {
        let items = m[2].replace(['(', ')'], "");
        for item in items.split(',') {
            // The fork's `(\w+)\s*$` on the trimmed item: its last word, if it ends in one.
            let item = item.trim();
            let start = item.rfind(|c: char| !is_python_word_char(c)).map_or(0, |at| at + 1);
            if start < item.len() {
                names.insert(item[start..].to_owned(), m[1].to_owned());
            }
        }
    }
    names
}
