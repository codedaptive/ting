//! Done 11's `B1-answer`: every place src/other.rs::helper is named (SPEC-ting-xiu.md:22-25).
use serde_json::Value;

use super::{case_json, holds_string, XiuAnswers};

const OTHER: &str = "src/other.rs";
const KINDS: [&str; 4] = ["definition", "use", "import", "test-name"];

/// `b1`'s places (key `places` or `references`) hold at least a `definition` at src/other.rs line 5 and a `use` at
/// line 10 (the call in `wrap`); every place has a string `file`, integer `line`, `col` and `end_col`, a `kind` the
/// spec names and a boolean `verified`; and the disk hash `hash.b1.src/other.rs` is a string value somewhere in the
/// answer (:23 does not fix where).
pub fn references_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "b1")?;
    let places = ["places", "references"]
        .iter()
        .find_map(|key| answer[key].as_array())
        .ok_or_else(|| format!("no places array: {answer}"))?;
    if let Some(place) = places.iter().find(|place| !well_formed(place)) {
        return Err(format!("a place lacks the spec's fields: {place}"));
    }
    for (kind, line) in [("definition", 5), ("use", 10)] {
        let found = places.iter().any(|place| {
            place["kind"].as_str() == Some(kind)
                && place["file"].as_str() == Some(OTHER)
                && place["line"].as_i64() == Some(line)
        });
        if !found {
            return Err(format!("no {kind} at {OTHER} line {line}: {answer}"));
        }
    }
    let key = format!("hash.b1.{OTHER}");
    let disk = answers.facts.get(&key).ok_or_else(|| format!("no fact {key}"))?;
    if !holds_string(&answer, disk) {
        return Err(format!("the disk hash {disk} of {OTHER} is not in the answer"));
    }
    Ok(format!("{} places: definition line 5, use line 10; the disk hash", places.len()))
}

fn well_formed(place: &Value) -> bool {
    place["file"].is_string()
        && ["line", "col", "end_col"].iter().all(|key| place[key].as_i64().is_some())
        && place["kind"].as_str().is_some_and(|kind| KINDS.contains(&kind))
        && place["verified"].is_boolean()
}
