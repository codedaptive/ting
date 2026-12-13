//! Done 11's hash rows on a file Tessera does not index and on a file edited after indexing (SPEC-ting-xiu.md:5, :7;
//! server spec rules 35 and 36).
use serde_json::Value;

use super::{case_bytes, case_json, check_hash, check_span, judged, XiuAnswers, XiuOwner, XiuVerdict};

const SHAPES: &str = "src/shapes.rs";
const CIRCLE: &str = "src/shapes.rs::Circle";

/// `A1-unindexed` on `a1_unindexed` (rule 35), then `A1-stale` on `a1_stale` (rule 36) and `A2-stale` on `a2_stale`
/// (rule 35), both asked after a line was prepended to src/shapes.rs with no `changed` call. Each stale row passes
/// either way the spec allows: `stale: true` with the disk hash, or a re-read answer at the moved lines; its answer
/// says which. `A1-stale` also keeps the id `src/shapes.rs::Circle` on both ways (:7: the id is stable while the
/// file and qualified name are unchanged).
pub fn judge_stale(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    vec![
        judged("A1-unindexed", ":5; server rule 35", XiuOwner::Symbol, unindexed(answers)),
        judged("A1-stale", ":5, :7; server rule 36", XiuOwner::Symbol, symbol_stale(answers)),
        judged("A2-stale", ":5; server rule 35", XiuOwner::SymbolsIn, symbols_in_stale(answers)),
    ]
}

/// notes.txt with its disk hash and a non-empty `not_indexed` string; never stale, no source, no symbols.
fn unindexed(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "a1_unindexed")?;
    if answer["file"].as_str() != Some("notes.txt") {
        return Err(format!("file is {}", answer["file"]));
    }
    check_hash(answers, "a1_unindexed", "notes.txt", &answer)?;
    let not_indexed = answer["not_indexed"].as_str().filter(|words| !words.is_empty());
    let has_symbols = answer["symbols"].as_array().is_some_and(|symbols| !symbols.is_empty());
    match (not_indexed, is_stale(&answer), answer.get("source").is_some(), has_symbols) {
        (Some(words), false, false, false) => Ok(format!("notes.txt, its disk hash, not_indexed: {words}")),
        _ => Err(format!("not a not_indexed answer: {answer}")),
    }
}

fn symbol_stale(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "a1_stale")?;
    check_hash(answers, "a1_stale", SHAPES, &answer)?;
    if answer["id"].as_str() != Some(CIRCLE) {
        return Err(format!("id is {}, not {CIRCLE}", answer["id"]));
    }
    if is_stale(&answer) {
        return match answer.get("source") {
            None => Ok("stale: true with the disk hash".into()),
            Some(_) => Err("stale: true but carries source".into()),
        };
    }
    check_span(&answer, case_bytes(answers, "a1_stale", SHAPES)?)?;
    match answer["start_line"].as_u64() {
        Some(3) => Ok("re-read: Circle at line 3 with the disk hash".into()),
        _ => Err(format!("not stale, but Circle starts at line {}, not 3", answer["start_line"])),
    }
}

fn symbols_in_stale(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "a2_stale")?;
    check_hash(answers, "a2_stale", SHAPES, &answer)?;
    let symbols = answer["symbols"].as_array().ok_or("no symbols array")?;
    if is_stale(&answer) {
        return match symbols.len() {
            0 => Ok("stale: true, no symbols, the disk hash".into()),
            n => Err(format!("stale: true but lists {n} symbols")),
        };
    }
    let circle = symbols.iter().find(|symbol| symbol["name"].as_str() == Some("Circle"));
    match circle.map(|symbol| symbol["start_line"].as_u64()) {
        Some(Some(3)) => Ok("re-read: Circle at line 3 with the disk hash".into()),
        _ => Err(format!("not stale, but Circle is not at line 3: {}", circle.unwrap_or(&Value::Null))),
    }
}

fn is_stale(answer: &Value) -> bool {
    answer["stale"].as_bool() == Some(true)
}
