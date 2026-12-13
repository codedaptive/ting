//! `find_named_reexports`: `export { ... } from '...'` statements.

use super::is_id_continue::boundary_before;
use super::strip_js_comments::clean_specifier_list;
use super::is_id_continue::is_id_continue;
use super::parse_braced_list::parse_braced_list;
use super::parse_braced_list::parse_from_clause;
use super::parse_specifier::parse_specifier;
use super::is_id_continue::skip_whitespace;
use super::parse_specifier::split_specifier_list;
use resolve_base_model::types::ReExport;
use std::sync::OnceLock;
use regex::Regex;

/// The position of the `{` after `export`, whitespace and an optional `type` modifier (itself followed by optional
/// whitespace), or `None`.
fn list_start(s: &str, export_end: usize) -> Option<usize> {
    let at = skip_whitespace(s, export_end);
    match s[at..].strip_prefix("type") {
        Some(rest) if !rest.chars().next().is_some_and(is_id_continue) => {
            Some(skip_whitespace(s, s.len() - rest.len()))
        }
        _ => Some(at),
    }
}

/// `export [type] { a, b as c } from '...'`, with the `type` modifier on the list or on an item (`{ type a }`). Each
/// item is a re-export named by its local name. The list is cleaned of comments again: the file-wide pass can lose its
/// place (a JSX `Don't`, a regex literal holding a quote) and leave one in the list. Expects comment-free text.
pub(super) fn find_named_reexports(cleaned: &str) -> Vec<ReExport> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(offset) = cleaned[from..].find("export") {
        let at = from + offset;
        from = at + "export".len();
        if cleaned[from..].chars().next().is_some_and(is_id_continue)
            || !boundary_before(cleaned, at)
        {
            continue;
        }
        let Some(open) = list_start(cleaned, from) else {
            continue;
        };
        let Some((inner, after_list)) = parse_braced_list(cleaned, open) else {
            continue;
        };
        let Some((source, end)) = parse_from_clause(cleaned, skip_whitespace(cleaned, after_list))
        else {
            continue;
        };
        for item in split_specifier_list(&clean_specifier_list(inner)) {
            if let Some(spec) = parse_specifier(item) {
                out.push(ReExport::Named {
                    exported_name: spec.local,
                    original_name: spec.imported,
                    source: source.clone(),
                });
            }
        }
        from = end;
    }
    out
}

fn wildcard_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r#"^export\s*(?:type\s*)?\*(?:\s*as(?:\s+([$_\p{ID_Start}][$‌‍\p{ID_Continue}]*)"#,
            r#"|\s*("(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')))?\s*from\s*['"]([^'"]+)['"]"#
        ))
        .expect("static pattern")
    })
}

/// `export [type] * from '...'` is a wildcard; `export * as ns from '...'` (or `as "my ns"`) exports the namespace
/// alone. `export` must be a whole word. Expects comment-free text.
pub(super) fn find_wildcard_reexports(cleaned: &str) -> Vec<ReExport> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(offset) = cleaned[from..].find("export") {
        let at = from + offset;
        from = at + "export".len();
        let after_word = cleaned[from..].chars().next().is_some_and(is_id_continue);
        if after_word || !boundary_before(cleaned, at) {
            continue;
        }
        let Some(caps) = wildcard_re().captures(&cleaned[at..]) else {
            continue;
        };
        let namespace = caps
            .get(1)
            .map(|m| m.as_str())
            .or_else(|| caps.get(2).map(|m| &m.as_str()[1..m.as_str().len() - 1]));
        let source = caps[3].to_string();
        out.push(match namespace.filter(|n| !n.is_empty()) {
            Some(ns) => ReExport::Namespace {
                exported_name: ns.to_string(),
                source,
            },
            None => ReExport::Wildcard { source },
        });
        from = at + caps[0].len();
    }
    out
}
