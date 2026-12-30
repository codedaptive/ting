//! The JSON object one case's call answered.
use serde_json::Value;

use super::{mcp_result_text, XiuAnswers};

/// The case's result text parsed as a JSON object. No `calls/<case>.json` is an error saying so; a result with
/// `isError` is an error quoting its text; a text that is not a JSON object is an error that is the text itself, so
/// the report shows what the tool said.
pub fn case_json(answers: &XiuAnswers, case: &str) -> Result<Value, String> {
    let stdout = answers.calls.get(case).ok_or_else(|| format!("no answer for {case}"))?;
    let (text, is_error) = mcp_result_text(stdout)?;
    if is_error {
        return Err(format!("isError: {text}"));
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(value) if value.is_object() => Ok(value),
        _ => Err(text),
    }
}
