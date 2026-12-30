//! One case step's raw answer and the state it names.
use super::{answer_state, CaseFiles, NamedState};

/// The raw answer of `step` in `case` and the state it names (`answer_state`). Err says why the step cannot be
/// judged as a freshness answer: the case wrote no such answer, or the answer names no state.
pub fn step_state<'a>(case: &'a CaseFiles, step: &str) -> Result<(&'a str, NamedState), String> {
    let text = case.steps.get(step).ok_or(format!("the case wrote no `{step}` answer"))?;
    let (state, _) = answer_state(text);
    let state = state.map_err(|why| format!("names no index state: {why}"))?;
    Ok((text, state))
}
