//! The sources a Python file imports a name from.

use std::collections::HashSet;
use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::module_scope::{
    python_line_bindings, python_member_lines, python_statement_starts, PythonBinding,
};

/// Fork `\bimport\b` (name-matcher.ts:1085), `\b` ASCII as in JavaScript.
static IMPORT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)import(?-u:\b)").ok());

/// The distinct sources `file_path` imports `name` from, at any scope (fork `pythonImportKeys` and
/// `scanPythonImportKeys`, name-matcher.ts:1067-1089): `from a import name` gives `a:name`, `import a.b as name`
/// gives `a.b:*`. Only lines that start a statement and spell the word `import` are read, each with its
/// continuation lines.
pub fn python_import_keys(
    name: &str,
    file_path: &str,
    ctx: &dyn ResolutionContext,
) -> HashSet<String> {
    let lines = python_member_lines(file_path, ctx);
    let statements = python_statement_starts(file_path, ctx);
    let Some(import) = IMPORT.as_ref() else {
        return HashSet::new();
    };
    (0..lines.len())
        .filter(|&i| statements.get(i).copied().unwrap_or(false) && import.is_match(&lines[i]))
        .flat_map(|i| python_line_bindings(&lines, i, &statements, name))
        .filter_map(|b| match b {
            PythonBinding::Import { key } => Some(key),
            _ => None,
        })
        .collect()
}
