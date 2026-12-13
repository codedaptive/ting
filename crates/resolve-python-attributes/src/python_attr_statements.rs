//! What a Python class's own body says one of its attributes holds.

use std::sync::Arc;

use ::regex::Regex;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::text::{python_indent, python_line_at};
use shared_model::{Node, NodeKind};

use crate::python_attr_assignment::python_attr_assignment;
use crate::python_attr_statement_evidence::python_attr_statement_evidence;
use resolve_python_classes::python_lines;
use resolve_python_methods::{PythonMethodScope, python_scope_line};
use crate::python_evidence::PythonEvidence;

/// Whether `owner`'s own body mentions `attr`, and the evidence of every statement there that assigns it (fork
/// `pythonAttrStatements` and `pythonAttrStatementsUncached`, name-matcher.ts:28248-28262 and :28264-28338, without
/// the memo). The body is read from `python_lines` (an unreadable file mentions nothing), blank lines and lines of
/// nested classes skipped, and method and nested-`def` lines tracked by `python_scope_line`. At the body's indent a
/// class-level `attr = v` / `attr: T` counts; deeper, `self.attr` or `cls.attr` with `= v` or `: T`
/// (`python_attr_assignment`). Any such statement is a mention, typed or not: it shadows every base. Its evidence is
/// `python_attr_statement_evidence`'s, except inside a def nested in a method (a callback), which gives none.
pub(crate) fn python_attr_statements(owner: &Node, attr: &str, ctx: &dyn ResolutionContext) -> (bool, Vec<PythonEvidence>) {
    let Some(lines) = python_lines(ctx, &owner.file_path) else {
        return (false, Vec::new());
    };
    let nested = nested_classes(owner, ctx);
    let (class_level, via_self) = attr_patterns(attr);
    let end = owner.end_line as usize;
    let mut scope = PythonMethodScope::default();
    let mut mentioned = false;
    let mut evidence = Vec::new();
    let mut ln = owner.start_line as usize + 1;
    while ln <= end {
        let at = ln;
        ln += 1;
        let line = python_line_at(&lines, at);
        if line.trim().is_empty() || in_any(&nested, at) || !python_scope_line(&mut scope, &lines, at, end) {
            continue;
        }
        let indent = python_indent(line);
        let at_body = scope.body_indent == Some(indent);
        let pattern = if at_body { &class_level } else { &via_self };
        let Some((annotation, value)) = python_attr_assignment(pattern.as_deref(), line.trim()) else {
            continue;
        };
        mentioned = true;
        // A callback's `self.x = c` reads that def's own names: it shadows a base but says nothing usable here.
        if scope.nested_def_indent.is_some_and(|d| indent > d) {
            continue;
        }
        let in_def = !at_body && scope.def_start.is_some();
        let (found, last) = python_attr_statement_evidence(&lines, at, end, annotation, value, in_def, &scope);
        evidence.extend(found);
        ln = last + 1;
    }
    (mentioned, evidence)
}

/// The line spans of the classes nested in `owner` (fork name-matcher.ts:28271-28273).
fn nested_classes(owner: &Node, ctx: &dyn ResolutionContext) -> Vec<(usize, usize)> {
    ctx.get_nodes_in_file(&owner.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.id != owner.id)
        .filter(|n| n.start_line > owner.start_line && n.end_line <= owner.end_line)
        .map(|n| (n.start_line as usize, n.end_line as usize))
        .collect()
}

/// Whether line `ln` lies in one of `spans`.
fn in_any(spans: &[(usize, usize)], ln: usize) -> bool {
    spans.iter().any(|&(s, e)| (s..=e).contains(&ln))
}

/// The class-level and the `self.`/`cls.` patterns for `attr` (fork name-matcher.ts:28277-28278). The fork's
/// `=(?!=)\s*(.+?)` has no look-ahead here: on trimmed text the value either follows whitespace (group 2) or opens
/// with a character that is neither `=` nor whitespace (group 3).
fn attr_patterns(attr: &str) -> (Option<Arc<Regex>>, Option<Arc<Regex>>) {
    let a = ::regex::escape(attr);
    let class_level = cached_regex(&format!(r"^{a}\s*(?::\s*([^=]+?))?\s*(?:=\s*(.+?))?\s*$"));
    let via_self = cached_regex(&format!(
        r"(?-u:\b)(?:self|cls)\.{a}\s*(?::\s*([^=]+?))?\s*(?:=(?:\s+(.+?)|([^=\s].*?)))?\s*$"
    ));
    (class_level, via_self)
}
