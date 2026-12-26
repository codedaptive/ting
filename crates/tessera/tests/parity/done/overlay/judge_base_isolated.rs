use serde_json::Value;

use crate::done::freshness::split_raw;
use crate::done::Assertion;

pub fn judge_base_isolated(answer: &str) -> Assertion {
    let (pass, evidence) = match names_added(answer) {
        Ok(false) => (true, "the base's `query added` names no node `added` before the landing".to_string()),
        Ok(true) => (false, "the base's `query added` names the worktree's `added` before the landing".to_string()),
        Err(why) => (false, format!("the base's `query added` {why}")),
    };
    Assertion {
        id: "6b4".into(),
        pass,
        evidence,
        owner: "sync".into(),
        site: "crates/index/src/overlay/build_overlay.rs:35".into(),
    }
}

fn names_added(answer: &str) -> Result<bool, String> {
    let exit = answer.trim_end().lines().last().unwrap_or("");
    if exit != "--- exit 0 ---" {
        return Err(format!("did not exit 0: {exit}"));
    }
    let doc: Value = serde_json::from_str(&split_raw(answer).stdout.join("\n"))
        .map_err(|error| format!("stdout is not JSON: {error}"))?;
    let hits = doc.get("results").unwrap_or(&doc).as_array();
    Ok(hits.is_some_and(|hits| hits.iter().any(|hit| hit["node"]["name"] == "added")))
}
