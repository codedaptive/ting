//! Done 11's `A1-candidates` row: a name matching two symbols answers candidates (SPEC-ting-xiu.md:14).
use serde_json::Value;

use super::{case_json, check_hash, judged, XiuAnswers, XiuOwner, XiuVerdict};

/// The fields each candidate carries: every field of one symbol except `source`.
const FIELDS: [&str; 9] = ["id", "name", "kind", "file", "start_line", "end_line", "start_byte", "end_byte", "hash"];

/// `A1-candidates` on `a1_candidates` (`draw`, defined in src/shapes.rs and src/other.rs): at least two candidates,
/// both files among them, each with the nine fields and no `source`, each hash the disk hash of its own file.
pub fn judge_candidates(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    vec![judged("A1-candidates", ":14", XiuOwner::Symbol, candidates(answers))]
}

fn candidates(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "a1_candidates")?;
    let list = answer["candidates"].as_array().ok_or("no candidates array")?;
    if list.len() < 2 {
        return Err(format!("{} candidates", list.len()));
    }
    let files: Vec<&str> = list.iter().filter_map(|entry| entry["file"].as_str()).collect();
    for want in ["src/shapes.rs", "src/other.rs"] {
        if !files.contains(&want) {
            return Err(format!("no candidate in {want} (files: {})", files.join(", ")));
        }
    }
    for entry in list {
        candidate(answers, entry)?;
    }
    Ok(format!("{} candidates in {}", list.len(), files.join(", ")))
}

fn candidate(answers: &XiuAnswers, entry: &Value) -> Result<(), String> {
    if let Some(field) = FIELDS.into_iter().find(|field| entry.get(field).is_none()) {
        return Err(format!("a candidate has no {field}: {entry}"));
    }
    if entry.get("source").is_some() {
        return Err(format!("a candidate carries source: {}", entry["id"]));
    }
    check_hash(answers, "a1_candidates", entry["file"].as_str().unwrap_or_default(), entry)
}
