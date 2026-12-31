//! Done 11's `A3-answer`: parse-check on valid and on broken content (SPEC-ting-xiu.md:17).
use serde_json::Value;

use super::{case_json, XiuAnswers};

/// `a3` (`pub fn ok() {}`) answers `parses: true` with no errors; `a3_bad` (`pub fn broken( {`) answers
/// `parses: false` and a non-empty `errors` array whose every entry has an integer `line`, an integer `col` and a
/// non-empty string `message`.
pub fn parse_check_answer(answers: &XiuAnswers) -> Result<String, String> {
    let good = case_json(answers, "a3")?;
    let errorless = good["errors"].as_array().is_none_or(Vec::is_empty);
    if good["parses"].as_bool() != Some(true) || !errorless {
        return Err(format!("valid content: {good}"));
    }
    let bad = case_json(answers, "a3_bad")?;
    let errors = bad["errors"].as_array().filter(|errors| !errors.is_empty());
    match errors {
        Some(errors) if bad["parses"].as_bool() == Some(false) && errors.iter().all(located) => {
            Ok(format!("parses: true; broken content parses: false with {} errors", errors.len()))
        }
        _ => Err(format!("broken content: {bad}")),
    }
}

fn located(error: &Value) -> bool {
    error["line"].as_i64().is_some()
        && error["col"].as_i64().is_some()
        && error["message"].as_str().is_some_and(|message| !message.is_empty())
}
