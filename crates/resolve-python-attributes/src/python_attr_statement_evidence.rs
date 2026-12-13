//! The evidence one Python attribute statement gives.

use ::resolve_base::python::text::PYTHON_IDENTIFIER;

use resolve_python_text::{python_bound_in_def, python_joined_value};
use crate::python_annotation_evidence::python_annotation_evidence;
use crate::python_value_callees::python_value_callees;
use crate::python_value_evidence::python_value_evidence;
use crate::python_evidence::PythonEvidence;
use resolve_python_methods::PythonMethodScope;

/// The evidence of the attribute statement on 1-based line `at` and the last line it used (fork
/// name-matcher.ts:28316-28335). An annotation is `python_annotation_evidence`. A value is joined with its
/// continuation lines up to line `end` (`python_joined_value`); inside a method (`in_def`) it is no evidence when
/// the method rebinds, before `at`, a callee it calls or the bare name it is (`python_bound_in_def`), and it is read
/// with the method's signature (`python_value_evidence`); outside one, a `Type` is marked `class_level`.
pub(crate) fn python_attr_statement_evidence(
    lines: &[String],
    at: usize,
    end: usize,
    annotation: Option<String>,
    value: Option<String>,
    in_def: bool,
    scope: &PythonMethodScope,
) -> (Option<PythonEvidence>, usize) {
    let first = match (annotation, value) {
        (Some(t), _) => return (python_annotation_evidence(&t), at),
        (None, Some(v)) => v,
        (None, None) => return (None, at),
    };
    let (value, last) = python_joined_value(lines, at, &first, end);
    if let Some(def) = scope.def_start.filter(|_| in_def) {
        if rebound(lines, def, at, value.trim()) {
            return (None, last);
        }
    }
    let evidence = python_value_evidence(&value, scope.signature.as_deref().filter(|_| in_def)).map(|ev| match ev {
        PythonEvidence::Type { name, .. } if !in_def => PythonEvidence::Type { name, class_level: true },
        other => other,
    });
    (evidence, last)
}

/// Whether the method from `def` rebinds, before line `at`, a callee the value reads or the bare name it is (fork
/// name-matcher.ts:28326-28331).
fn rebound(lines: &[String], def: usize, at: usize, v: &str) -> bool {
    python_value_callees(v)
        .iter()
        .any(|c| python_bound_in_def(lines, def, at, c.split('.').next().unwrap_or(c), true))
        || (PYTHON_IDENTIFIER.as_ref().is_some_and(|re| re.is_match(v)) && python_bound_in_def(lines, def, at, v, false))
}
