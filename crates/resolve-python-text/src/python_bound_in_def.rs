//! Whether a Python `def` rebinds a name before a line.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_python::text::{python_assign_targets, python_def_statements, python_target_binds};

/// Fork `\((.*)\)` (name-matcher.ts:28218).
static PARAMS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\((.*)\)").ok());
/// Fork `^(?:from|import)\b` (name-matcher.ts:28230), `\b` ASCII.
static IMPORT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(?:from|import)(?-u:\b)").ok());

/// Whether `name` is rebound inside the `def` on 1-based line `def_line` before line `upto` (fork
/// `pythonBoundInDef`, name-matcher.ts:28214-28234): a parameter (only when `params`), an assignment target that
/// binds it (`python_assign_targets`, `python_target_binds`), a `for` target, a walrus, an `as` target outside an
/// import, or a nested `def`/`class` of that name, read over `python_def_statements`' body. A call spelled
/// `name(...)` there is then not the module's class or function. A keyword argument, an attribute, a comparison,
/// text in a string, a line in a nested `def` and an import of the name are no rebinding.
pub fn python_bound_in_def(lines: &[String], def_line: usize, upto: usize, name: &str, params: bool) -> bool {
    let (header, body) = python_def_statements(lines, def_line, upto);
    if params && parameter_names(&header).iter().any(|p| p == name) {
        return true;
    }
    let n = ::regex::escape(name);
    // The fork's `(?<![.\w])` before the name, without look-behind: the name opens the `for` target or follows a
    // target character that is no word character (the target class holds no `.`).
    let word = r"[A-Za-z0-9_\s,()\[\]]";
    let target = r"[\s,()\[\]]";
    let loop_target =
        cached_regex(&format!(r"^(?:async\s+)?for\s+(?:{word}*{target})?{n}(?-u:\b){word}*(?-u:\b)in(?-u:\b)"));
    let as_target = cached_regex(&format!(r"(?-u:\b)as\s+\(?\s*{n}(?-u:\b)"));
    let walrus = cached_regex(&format!(r"(?:^|[^.A-Za-z0-9_]){n}\s*:="));
    let hits = |re: Option<&Regex>, st: &str| re.is_some_and(|re| re.is_match(st));
    body.iter().any(|line| {
        line.nested.as_deref() == Some(name)
            || line.statements.iter().any(|st| {
                python_assign_targets(st).iter().any(|t| python_target_binds(t, name))
                    || hits(loop_target.as_deref(), st)
                    || hits(walrus.as_deref(), st)
                    || (!hits(IMPORT.as_ref(), st) && hits(as_target.as_deref(), st))
            })
    })
}

/// The parameter names of a `def` header: each comma-separated part of its parenthesised list, trimmed, without a
/// leading `*` or `**`, up to `:` or `=`.
fn parameter_names(header: &str) -> Vec<String> {
    let list = PARAMS.as_ref().and_then(|re| re.captures(header)).and_then(|c| c.get(1)).map_or("", |m| m.as_str());
    list.split(',')
        .map(|p| {
            let p = p.trim();
            let p = p.strip_prefix("**").or_else(|| p.strip_prefix('*')).unwrap_or(p);
            p.split([':', '=']).next().unwrap_or("").trim().to_string()
        })
        .collect()
}
