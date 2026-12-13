//! `routine_result_type`: the type name a Pascal function returns.

use std::sync::OnceLock;

use shared_model::Node;
use regex::Regex;

fn result_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r":\s*([A-Za-z_][\w.]*)\s*;?\s*$").expect("literal regex"))
}

/// The routine's return type, else the name after the last `:` its signature ends with (`(A: Integer): TFoo;`);
/// `None` when neither names one, or the return type is empty (the fork's `routine.returnType ??
/// /:\s*([A-Za-z_][\w.]*)\s*;?\s*$/.exec(routine.signature)`, pascal-scope.ts:614, 1077).
pub(crate) fn routine_result_type(routine: &Node) -> Option<String> {
    match &routine.return_type {
        Some(written) => (!written.is_empty()).then(|| written.clone()),
        None => result_re().captures(routine.signature.as_deref()?).map(|c| c[1].to_string()),
    }
}
