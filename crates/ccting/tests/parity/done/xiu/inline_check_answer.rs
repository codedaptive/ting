//! Done 11's `C3-answer`: whether src/shapes.rs::make_circle can be inlined (SPEC-ting-xiu.md:37-39).
use super::{case_json, XiuAnswers};

/// `c3` answers `inlinable: true`, a string `body` containing `Circle { radius: 1.0 }` (make_circle's one
/// expression) and a `params` array. `inlinable: false` fails with its reason as the answer.
pub fn inline_check_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "c3")?;
    if answer["inlinable"].as_bool() == Some(false) {
        return Err(format!("inlinable: false, reason {}", answer["reason"]));
    }
    let body = answer["body"].as_str().filter(|body| body.contains("Circle { radius: 1.0 }"));
    match body {
        Some(body) if answer["inlinable"].as_bool() == Some(true) && answer["params"].is_array() => {
            Ok(format!("inlinable: true, body {body:?}"))
        }
        _ => Err(format!("not inlinable with make_circle's body and params: {answer}")),
    }
}
