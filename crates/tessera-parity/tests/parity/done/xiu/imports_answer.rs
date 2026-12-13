//! Done 11's `C2-answer`: the imports of src/other.rs (SPEC-ting-xiu.md:36).
use serde_json::Value;

use super::{answer_values, case_json, XiuAnswers};

/// `c2` has a top-level array (the spec names no key) with the entry for line 1: `line` 1, a `text` containing
/// `use crate::shapes::Circle`, `names` holding `Circle` and a `from` containing `shapes`.
pub fn imports_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "c2")?;
    let found = answer_values(&answer).filter_map(Value::as_array).flatten().any(|entry| {
        entry["line"].as_i64() == Some(1)
            && entry["text"].as_str().is_some_and(|text| text.contains("use crate::shapes::Circle"))
            && entry["names"].as_array().is_some_and(|names| names.contains(&Value::from("Circle")))
            && entry["from"].as_str().is_some_and(|from| from.contains("shapes"))
    });
    if found {
        Ok("line 1: use crate::shapes::Circle, names Circle, from shapes".into())
    } else {
        Err(format!("no import of Circle from shapes at line 1: {answer}"))
    }
}
