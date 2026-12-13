//! The names a Python value calls as a whole expression.

use resolve_python_text::{PYTHON_AWAIT_PREFIX, PYTHON_WHOLE_CALL, python_conditional_arms, python_expr_shape};

/// The callees `value` calls as the whole expression or as a top-level conditional arm, in order (fork
/// `pythonValueCallees`, name-matcher.ts:28060-28066): `await make()` gives `make`, `A() if t else pkg.make()`
/// gives `A` and `pkg.make`, `Pool().acquire()` none. A local rebinding of one of them makes the value's evidence
/// wrong.
pub(crate) fn python_value_callees(value: &str) -> Vec<String> {
    let value = value.trim();
    if let Some((a, b)) = python_conditional_arms(value) {
        return [a, b].iter().flat_map(|arm| python_value_callees(arm)).collect();
    }
    let unawaited = PYTHON_AWAIT_PREFIX.as_ref().map_or(value.into(), |re| re.replace(value, ""));
    python_expr_shape(&unawaited)
        .and_then(|shape| Some(PYTHON_WHOLE_CALL.as_ref()?.captures(&shape)?.get(1)?.as_str().to_string()))
        .into_iter()
        .collect()
}
