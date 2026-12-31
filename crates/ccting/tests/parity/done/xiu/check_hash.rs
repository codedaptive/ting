//! An answer's file hash against the disk hash done-11.sh took (SPEC-ting-xiu.md:5).
use serde_json::Value;

use super::XiuAnswers;

/// `Ok` when `answer.hash` equals the fact `hash.<case>.<path>` (shasum of the bytes copied right after the call).
/// The two are compared as given strings.
pub fn check_hash(answers: &XiuAnswers, case: &str, path: &str, answer: &Value) -> Result<(), String> {
    let key = format!("hash.{case}.{path}");
    let disk = answers.facts.get(&key).ok_or_else(|| format!("no fact {key}"))?;
    let hash = answer["hash"].as_str().ok_or_else(|| format!("no hash for {path}"))?;
    if hash == disk {
        Ok(())
    } else {
        Err(format!("hash {hash} for {path} is not the disk hash {disk}"))
    }
}
