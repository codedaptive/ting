//! What an assigned Python value says an attribute holds.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_python::text::PYTHON_IDENTIFIER;

use resolve_python_text::{PYTHON_AWAIT_PREFIX, PYTHON_WHOLE_CALL, python_conditional_arms, python_expr_shape};
use crate::python_annotation_evidence::python_annotation_evidence;
use crate::python_evidence::PythonEvidence;
use crate::python_runtime_types::PYTHON_RUNTIME_TYPES;

/// Fork `^(?:S(?: S)*|-?\d[\w.]*|True|False|\[\]|\{\}|\(\))$` (name-matcher.ts:28016), `\w` and `\d` ASCII.
static LITERAL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:S(?: S)*|-?[0-9][A-Za-z0-9_.]*|True|False|\[\]|\{\}|\(\))$").ok());

/// What an assigned value says the attribute holds (fork `pythonValueEvidence`, name-matcher.ts:28005-28031). A
/// top-level conditional is `Arms` when both arms have evidence, else `None`. Otherwise a leading `await` is noted
/// and dropped, and the value's shape (`python_expr_shape`) decides: a literal or empty display is `Runtime`; a call
/// that is the whole value is `Runtime` for a runtime type, `Type` for a capitalised last segment (`Client(...)`,
/// `models.Client(...)`), else `Factory` (`make()`, `Client.from_env()`). An awaited literal, runtime type or class
/// is `None`. A bare name read in a `def` whose `signature` annotates that parameter is the annotation's evidence.
/// A call that is not the whole value (`Pool().acquire()`) is `None`.
pub(crate) fn python_value_evidence(raw: &str, signature: Option<&str>) -> Option<PythonEvidence> {
    let v = raw.trim();
    if let Some((a, b)) = python_conditional_arms(v) {
        let a = python_value_evidence(&a, signature);
        let b = python_value_evidence(&b, signature);
        return Some(PythonEvidence::Arms(Box::new(a?), Box::new(b?)));
    }
    let (awaited, v) = unawaited(v);
    let shape = python_expr_shape(&v)?;
    if LITERAL.as_ref().is_some_and(|re| re.is_match(&shape)) {
        return (!awaited).then_some(PythonEvidence::Runtime);
    }
    match PYTHON_WHOLE_CALL.as_ref().and_then(|re| re.captures(&shape)).and_then(|c| c.get(1)) {
        Some(callee) => call_evidence(callee.as_str(), awaited),
        None => parameter_evidence(&v, signature.filter(|_| !awaited)),
    }
}

/// Whether `v` starts with `await` and whitespace, and `v` with that dropped (fork name-matcher.ts:28012-28013).
fn unawaited(v: &str) -> (bool, String) {
    let awaited = v.starts_with("await") && v[5..].starts_with(char::is_whitespace);
    match PYTHON_AWAIT_PREFIX.as_ref() {
        Some(re) if awaited => (true, re.replace(v, "").into_owned()),
        _ => (awaited, v.to_string()),
    }
}

/// A call that is the whole value (fork name-matcher.ts:28017-28024): a runtime type is `Runtime`, a capitalised
/// last segment constructs that class (`Type`), anything else is a `Factory`; awaited, the first two are `None`.
fn call_evidence(callee: &str, awaited: bool) -> Option<PythonEvidence> {
    if PYTHON_RUNTIME_TYPES.contains(&callee) {
        return (!awaited).then_some(PythonEvidence::Runtime);
    }
    if callee.rsplit('.').next().is_some_and(|last| last.starts_with(|c: char| c.is_ascii_uppercase())) {
        return (!awaited).then(|| PythonEvidence::Type { name: callee.to_string(), class_level: false });
    }
    Some(PythonEvidence::Factory { callee: callee.to_string(), awaited })
}

/// A bare name `v` that `signature` annotates as a parameter: that annotation's evidence (fork
/// name-matcher.ts:28025-28029).
fn parameter_evidence(v: &str, signature: Option<&str>) -> Option<PythonEvidence> {
    let signature = signature.filter(|_| PYTHON_IDENTIFIER.as_ref().is_some_and(|re| re.is_match(v)))?;
    let param = cached_regex(&format!(r"[(,]\s*\*{{0,2}}{}\s*:\s*([^,)=]+)", ::regex::escape(v)))?;
    python_annotation_evidence(param.captures(signature)?.get(1)?.as_str())
}
