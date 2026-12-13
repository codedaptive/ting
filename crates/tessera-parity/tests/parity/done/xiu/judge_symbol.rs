//! Done 11's A1 rows on one symbol by id (`a1_id`) and by name (`a1_name`) (SPEC-ting-xiu.md:7, :13).
use serde_json::Value;

use super::{case_bytes, case_json, check_hash, check_span, judged, XiuAnswers, XiuOwner, XiuVerdict};

const SHAPES: &str = "src/shapes.rs";
/// The fields SPEC-ting-xiu.md:13 lists for one symbol.
const FIELDS: [&str; 10] =
    ["id", "name", "kind", "file", "start_line", "end_line", "start_byte", "end_byte", "hash", "source"];

/// `A1-fields`, `A1-id`, `A1-hash` and `A1-span` on `a1_id` (Circle, lines 2-4), then `A1-name` on `a1_name`
/// (make_circle, lines 12-14). An `a1_id` that is not a JSON object fails all four of its rows with the same answer.
pub fn judge_symbol(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    let by_id = case_json(answers, "a1_id");
    let on_id = |check: fn(&XiuAnswers, &Value) -> Result<String, String>| {
        by_id.as_ref().map_err(String::clone).and_then(|answer| check(answers, answer))
    };
    vec![
        judged("A1-fields", ":13", XiuOwner::Symbol, on_id(fields)),
        judged("A1-id", ":7", XiuOwner::Symbol, on_id(id)),
        judged("A1-hash", ":5", XiuOwner::Symbol, on_id(|a, answer| hash(a, "a1_id", answer))),
        judged("A1-span", ":13", XiuOwner::Span, on_id(span)),
        judged("A1-name", ":13", XiuOwner::Symbol, by_name(answers)),
    ]
}

fn fields(_: &XiuAnswers, answer: &Value) -> Result<String, String> {
    let missing: Vec<&str> = FIELDS.into_iter().filter(|field| answer.get(field).is_none()).collect();
    if !missing.is_empty() {
        return Err(format!("missing {}", missing.join(", ")));
    }
    let named = (answer["name"].as_str(), answer["kind"].as_str(), answer["file"].as_str());
    if named != (Some("Circle"), Some("struct"), Some(SHAPES)) {
        return Err(format!("name, kind, file are {}, {}, {}", answer["name"], answer["kind"], answer["file"]));
    }
    Ok("all ten fields; Circle, struct, src/shapes.rs".into())
}

fn id(_: &XiuAnswers, answer: &Value) -> Result<String, String> {
    match answer["id"].as_str() {
        Some("src/shapes.rs::Circle") => Ok("src/shapes.rs::Circle".into()),
        _ => Err(format!("id is {}", answer["id"])),
    }
}

fn hash(answers: &XiuAnswers, case: &str, answer: &Value) -> Result<String, String> {
    check_hash(answers, case, SHAPES, answer).map(|()| "the disk hash".into())
}

fn span(answers: &XiuAnswers, answer: &Value) -> Result<String, String> {
    check_span(answer, case_bytes(answers, "a1_id", SHAPES)?)?;
    lines(answer, 2, 4)?;
    if !answer["source"].as_str().is_some_and(|source| source.starts_with("pub struct Circle")) {
        return Err("source does not start with \"pub struct Circle\"".into());
    }
    Ok(format!("bytes {}..{}, lines 2-4", answer["start_byte"], answer["end_byte"]))
}

fn by_name(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "a1_name")?;
    if answer.get("candidates").is_some() {
        return Err("candidates for a name with one symbol".into());
    }
    if answer["id"].as_str() != Some("src/shapes.rs::make_circle") {
        return Err(format!("id is {}", answer["id"]));
    }
    check_hash(answers, "a1_name", SHAPES, &answer)?;
    check_span(&answer, case_bytes(answers, "a1_name", SHAPES)?)?;
    lines(&answer, 12, 14)?;
    Ok("src/shapes.rs::make_circle, lines 12-14, the disk hash".into())
}

/// The fixture's lines for the symbol.
fn lines(answer: &Value, start: u64, end: u64) -> Result<(), String> {
    match (answer["start_line"].as_u64(), answer["end_line"].as_u64()) {
        (Some(s), Some(e)) if (s, e) == (start, end) => Ok(()),
        _ => Err(format!("lines {}-{}, not {start}-{end}", answer["start_line"], answer["end_line"])),
    }
}
