//! Done 11's `C1-answer`: how other files name src/shapes.rs's items in Rust (SPEC-ting-xiu.md:35).
use super::{answer_values, case_json, XiuAnswers};

/// `c1` has a top-level string value equal to `crate::shapes` (the spec names no key).
pub fn module_path_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "c1")?;
    if answer_values(&answer).any(|value| value.as_str() == Some("crate::shapes")) {
        Ok("crate::shapes".into())
    } else {
        Err(format!("no crate::shapes: {answer}"))
    }
}
