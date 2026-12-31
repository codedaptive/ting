//! Done 11's `B2-answer`: who reaches src/other.rs::helper (SPEC-ting-xiu.md:5, :27-29).
use super::{case_json, holds_string, XiuAnswers};

/// `b2` answers `reached: true`, a `by` entry `{id: "src/other.rs::wrap", file: "src/other.rs", line: 10, kind:
/// "call"}` (the call in `wrap`) and `from_outside: false` as a boolean (the fixture has no caller outside); and, as
/// an answer naming src/other.rs (:5), the disk hash `hash.b2.src/other.rs` is a string value somewhere in it.
pub fn reachable_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "b2")?;
    let by_wrap = answer["by"].as_array().is_some_and(|by| {
        by.iter().any(|entry| {
            entry["id"].as_str() == Some("src/other.rs::wrap")
                && entry["file"].as_str() == Some("src/other.rs")
                && entry["line"].as_i64() == Some(10)
                && entry["kind"].as_str() == Some("call")
        })
    });
    if answer["reached"].as_bool() != Some(true) || !by_wrap || answer["from_outside"].as_bool() != Some(false) {
        return Err(format!("not reached by wrap's call at line 10 from inside: {answer}"));
    }
    let key = "hash.b2.src/other.rs";
    let disk = answers.facts.get(key).ok_or_else(|| format!("no fact {key}"))?;
    if !holds_string(&answer, disk) {
        return Err(format!("the disk hash {disk} of src/other.rs is not in the answer"));
    }
    Ok("reached by src/other.rs::wrap's call at line 10; from_outside false; the disk hash".into())
}
