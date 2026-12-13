//! Whether a line of a Python class body is a statement of the class or of one of its methods.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::python::text::{python_indent, python_line_at};

use crate::python_method_signature::python_method_signature;
use crate::python_method_scope::PythonMethodScope;

/// Fork `^(?:async\s+)?def\s` (name-matcher.ts:28291, :28303).
static DEF: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(?:async\s+)?def\s").ok());

/// Steps `scope` over the non-blank class-body line `ln` and says whether it is a statement to read (fork
/// name-matcher.ts:28289-28306). The first such line sets the body's indent. A `def` at that indent opens a method:
/// its line and signature (`python_method_signature`, up to line `end`) are kept and it is no statement. A line at
/// or left of a nested `def`'s indent leaves that `def`; a `def` deeper than the body, outside a nested one, opens
/// a nested `def` and is no statement.
pub fn python_scope_line(scope: &mut PythonMethodScope, lines: &[String], ln: usize, end: usize) -> bool {
    let line = python_line_at(lines, ln);
    let indent = python_indent(line);
    let body = *scope.body_indent.get_or_insert(indent);
    let def = DEF.as_ref().is_some_and(|re| re.is_match(line.trim()));
    if def && indent == body {
        scope.def_start = Some(ln);
        scope.nested_def_indent = None;
        scope.signature = Some(python_method_signature(lines, ln, end));
        return false;
    }
    if scope.nested_def_indent.is_some_and(|d| indent <= d) {
        scope.nested_def_indent = None;
    }
    if scope.nested_def_indent.is_none() && def && indent > body {
        scope.nested_def_indent = Some(indent);
        return false;
    }
    true
}
