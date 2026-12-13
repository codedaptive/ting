//! `find_es_imports`: every ES import statement in a text.

use super::is_id_continue::boundary_before;
use super::parse_braced_list::parse_braced_list;
use super::parse_braced_list::parse_default_binding;
use super::parse_braced_list::parse_from_clause;
use super::parse_braced_list::parse_import_modifier;
use super::parse_braced_list::parse_namespace_binding;
use super::is_id_continue::skip_whitespace;

/// The `import ... from '...'` statements of `content`, left to right and not overlapping (a match is followed by a
/// search from its end).
pub(super) fn find_es_imports(content: &str) -> Vec<EsImport> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(offset) = content[from..].find("import") {
        let at = from + offset;
        match match_es_import(content, at) {
            Some(found) => {
                from = found.end;
                out.push(found);
            }
            None => from = at + "import".len(),
        }
    }
    out
}

/// A matched ES import statement: where it starts, what it binds and the module it names.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct EsImport {
    /// Byte offset of the `import` keyword.
    pub start: usize,
    /// Byte offset after the statement's closing quote.
    pub end: usize,
    pub default: Option<String>,
    /// The text inside `{ ... }`, as written.
    pub named: Option<String>,
    /// The `ns` of `* as ns`.
    pub namespace: Option<String>,
    pub source: String,
}

/// The text after the bindings: optional default, optional braced list, optional namespace, then `from '...'`. Each
/// part is tried with and without, as a backtracking regex would (`import from 'x'` binds nothing; `import from from
/// 'x'` binds a default named `from`).
fn match_bindings(s: &str, at: usize) -> Option<EsImport> {
    let defaults = [parse_default_binding(s, at), None];
    for default in defaults {
        let after_default = default.as_ref().map_or(at, |d| d.1);
        let lists = [
            parse_braced_list(s, after_default).map(|(list, end)| (list, skip_whitespace(s, end))),
            None,
        ];
        for list in lists {
            let after_list = list.map_or(after_default, |l| l.1);
            let spaces = [parse_namespace_binding(s, after_list), None];
            for namespace in spaces {
                let after_namespace = namespace.as_ref().map_or(after_list, |n| n.1);
                if let Some((source, end)) = parse_from_clause(s, after_namespace) {
                    return Some(EsImport {
                        start: 0,
                        end,
                        default: default.as_ref().map(|d| d.0.clone()),
                        named: list.map(|l| l.0.to_string()),
                        namespace: namespace.map(|n| n.0),
                        source,
                    });
                }
            }
        }
    }
    None
}

/// Matches `import [type|typeof|defer] [Default][,] [{ ... }] [* as ns] from '...'` with the `import` keyword at
/// `start`. A statement without `from` (`import './side-effect'`) is no match. The keyword must be a whole word,
/// followed by whitespace or directly by `{` or `*`.
pub(super) fn match_es_import(s: &str, start: usize) -> Option<EsImport> {
    let rest = s[start..].strip_prefix("import")?;
    if !boundary_before(s, start) {
        return None;
    }
    let keyword_end = s.len() - rest.len();
    let first = skip_whitespace(s, keyword_end);
    if first == keyword_end && !rest.starts_with(['{', '*']) {
        return None;
    }
    let starts = parse_import_modifier(s, first).into_iter().chain([first]);
    starts
        .filter_map(|at| match_bindings(s, at))
        .next()
        .map(|found| EsImport { start, ..found })
}
