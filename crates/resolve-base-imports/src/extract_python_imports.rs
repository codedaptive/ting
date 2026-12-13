//! `extract_python_imports`: the names a Python file imports (fork `extractPythonImports`, import-resolver.ts:2278-2313
//! at 4fdda779).

use std::sync::LazyLock;

use regex::Regex;

use super::is_id_continue::JS_SPACE;
use super::python_from_imports::python_from_imports;
use resolve_base_model::types::ImportMapping;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// The fork's `/^import[ \t]+((?:[^\n\\;]|\\\r?\n)+)/gm`: the list in group 1. A line starts after `\n`, `\r`, U+2028
/// or U+2029, JavaScript's line terminators; the separator is consumed before `import`, which is harmless since only
/// the group is read. A compile error finds nothing.
static IMPORT: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"(?m)(?:^|[\r\x{2028}\x{2029}])import[ \t]+((?:[^\n\\;]|\\\r?\n)+)")
});

/// One list item, trimmed of JavaScript whitespace: the fork's `^([\w.]+)(?:\s+as\s+(\w+))?$` with JavaScript's ASCII
/// `\w` and `\s` written out.
static ITEM: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{s}*([A-Za-z0-9_.]+)(?:{s}+as{s}+([A-Za-z0-9_]+))?{s}*$",
        s = JS_SPACE
    ))
});

static CONTINUATION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\\\r?\n"));

/// The import mappings of Python `content`, read over comment- and docstring-blanked text by the fork's rules, not
/// Python's scoping. First every `from X import ...` statement at any indent (`pythonFromImports`' `^[ \t]*from`,
/// :2253, read at :2283), one mapping per name, bound under its alias; `*` binds nothing. Then every
/// `import a.b [as x], ...` at column 0 only (:2295-2298), each a namespace with exported name `*` and the dotted
/// module as source, bound under its alias or else the last dotted segment (`split('.').pop()`, :2305): `import a.b.c`
/// binds `c`, where Python itself binds `a`.
pub(super) fn extract_python_imports(content: &str) -> Vec<ImportMapping> {
    let code = strip_comments_for_regex(content, CommentLang::Python);
    let mut out: Vec<ImportMapping> = python_from_imports(&code)
        .into_iter()
        .flat_map(|statement| {
            let source = statement.source;
            statement
                .names
                .into_iter()
                .map(move |(name, alias)| ImportMapping {
                    local_name: alias,
                    exported_name: name,
                    source: source.clone(),
                    is_default: false,
                    is_namespace: false,
                    resolved_path: None,
                })
        })
        .collect();
    let (Ok(import), Ok(item), Ok(continuation)) = (&*IMPORT, &*ITEM, &*CONTINUATION) else {
        return out;
    };
    for m in import.captures_iter(&code) {
        let list = continuation.replace_all(&m[1], " ");
        for im in list.split(',').filter_map(|raw| item.captures(raw)) {
            let module = &im[1];
            let local = im.get(2).map_or_else(
                || module.rsplit('.').next().unwrap_or(module),
                |a| a.as_str(),
            );
            out.push(ImportMapping {
                local_name: local.to_string(),
                exported_name: "*".to_string(),
                source: module.to_string(),
                is_default: false,
                is_namespace: true,
                resolved_path: None,
            });
        }
    }
    out
}
