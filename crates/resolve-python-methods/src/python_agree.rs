//! One Python type answer from several.

use crate::python_type_answer::PythonTypeAnswer;

/// The one answer several must agree on (fork `pythonAgree`, name-matcher.ts:28541-28545): `Unknown` for none, for
/// any `Unknown`, or for two that differ (a project class and `Runtime` differ); else the first.
pub fn python_agree(answers: &[PythonTypeAnswer]) -> PythonTypeAnswer {
    let key = |a: &PythonTypeAnswer| match a {
        PythonTypeAnswer::Class(n) => Some(n.id.clone()),
        _ => None,
    };
    match answers.first() {
        Some(first)
            if !answers.contains(&PythonTypeAnswer::Unknown) && answers.iter().all(|a| key(a) == key(first)) =>
        {
            first.clone()
        }
        _ => PythonTypeAnswer::Unknown,
    }
}
