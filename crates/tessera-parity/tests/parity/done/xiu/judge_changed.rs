//! Done 11's A4 rows: `changed` accepts the repository's files, refuses the rest with reasons, and the next answer
//! re-reads them (SPEC-ting-xiu.md:18; server spec rule 38).
use super::{case_bytes, case_json, check_hash, check_span, judged, XiuAnswers, XiuOwner, XiuVerdict};

const SHAPES: &str = "src/shapes.rs";

/// `A4-accepted` on `a4_changed` (paths src/shapes.rs, notes.txt, ../outside.rs) and `A4-reread` on
/// `a1_after_changed` (the function appended before the `changed` call).
pub fn judge_changed(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    vec![
        judged("A4-accepted", ":18; server rule 38", XiuOwner::Changed, accepted(answers)),
        judged("A4-reread", ":18", XiuOwner::Reread, reread(answers)),
    ]
}

/// The paths `changed` must refuse: notes.txt (no language Tessera parses) and ../outside.rs (outside the repository).
const REFUSED: [&str; 2] = ["notes.txt", "../outside.rs"];

/// src/shapes.rs is accepted and the two others are not; `refused` holds a `{path, reason}` entry for each of them
/// with a non-empty string reason (server spec rule 38).
fn accepted(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "a4_changed")?;
    let said = format!("accepted {}, refused {}", answer["accepted"], answer["refused"]);
    let accepted = answer["accepted"].as_array().ok_or_else(|| format!("no accepted array: {answer}"))?;
    let has = |path: &str| accepted.iter().any(|entry| entry.as_str() == Some(path));
    let refused = answer["refused"].as_array().map(Vec::as_slice).unwrap_or_default();
    let reasoned = |path: &str| {
        refused.iter().any(|entry| {
            entry["path"].as_str() == Some(path) && entry["reason"].as_str().is_some_and(|reason| !reason.is_empty())
        })
    };
    if has(SHAPES) && REFUSED.iter().all(|path| !has(path) && reasoned(path)) {
        Ok(said)
    } else {
        Err(said)
    }
}

fn reread(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "a1_after_changed")?;
    if answer.get("candidates").is_some() || answer["stale"].as_bool() == Some(true) {
        return Err(format!("not one fresh symbol: {answer}"));
    }
    if answer["id"].as_str() != Some("src/shapes.rs::added_later") {
        return Err(format!("id is {}", answer["id"]));
    }
    check_hash(answers, "a1_after_changed", SHAPES, &answer)?;
    check_span(&answer, case_bytes(answers, "a1_after_changed", SHAPES)?)?;
    if !answer["source"].as_str().is_some_and(|source| source.contains("added_later")) {
        return Err("source does not hold added_later".into());
    }
    Ok("src/shapes.rs::added_later re-read with the disk hash".into())
}
