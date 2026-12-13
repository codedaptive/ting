//! The state a JSON answer names in its members (SPEC-ting-server rule 53).
use serde_json::Value;

use super::{IndexLayer, NamedState};

/// The state the JSON document `stdout` names: `"indexState": [{"folder": "<path>", "revision": "<revision>" | null,
/// "writes": <count>}]`, top layer first and never empty, and `"staleFiles": ["<path>"]`, which comes after
/// `indexState` and is left out when it would be empty. `incomplete` and `unsettled` read the `completeness`
/// reasons: kind `incomplete-index`, and kind `cut-short` whose detail names the index changing (rule 54). `line` is
/// the 1-based line of `"indexState"`. Err says what is missing or misshaped.
pub fn json_state(stdout: &str) -> Result<NamedState, String> {
    let doc: Value = serde_json::from_str(stdout).map_err(|e| format!("stdout is not one JSON document: {e}"))?;
    if !doc.is_object() {
        return Err("the JSON answer is not an object, so it has no `indexState`".into());
    }
    let entries = doc.get("indexState").and_then(Value::as_array).ok_or("no `indexState` array")?;
    if entries.is_empty() {
        return Err("`indexState` is empty".into());
    }
    let layers = entries.iter().map(layer).collect::<Result<Vec<_>, _>>()?;
    let at = |key: &str| stdout.find(&format!("\"{key}\":"));
    let stale = match doc.get("staleFiles") {
        None => Vec::new(),
        Some(Value::Array(paths)) if paths.is_empty() => return Err("`staleFiles` is empty; it is left out when no file is stale".into()),
        Some(Value::Array(_)) if at("staleFiles") < at("indexState") => return Err("`staleFiles` comes before `indexState`".into()),
        Some(Value::Array(paths)) => paths
            .iter()
            .map(|path| path.as_str().map(str::to_string).ok_or("a `staleFiles` entry is not a string"))
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err("`staleFiles` is not an array".into()),
    };
    let reasons = doc.pointer("/completeness/reasons").and_then(Value::as_array).cloned().unwrap_or_default();
    let has = |kind: &str, words: &str| {
        reasons.iter().any(|reason| {
            reason["kind"] == kind && reason["detail"].as_str().is_some_and(|detail| detail.contains(words))
        })
    };
    let line = at("indexState").map_or(1, |offset| stdout[..offset].lines().count().max(1));
    Ok(NamedState {
        layers,
        stale,
        line,
        incomplete: has("incomplete-index", ""),
        unsettled: has("cut-short", "index changing"),
    })
}

/// One `indexState` entry.
fn layer(entry: &Value) -> Result<IndexLayer, String> {
    entry["folder"].as_str().filter(|folder| !folder.is_empty()).ok_or("an `indexState` entry has no `folder`")?;
    let revision = match &entry["revision"] {
        Value::Null => None,
        Value::String(revision) => Some(revision.clone()),
        _ => return Err("an `indexState` entry's `revision` is neither a string nor null".into()),
    };
    let writes = entry["writes"].as_u64().ok_or("an `indexState` entry's `writes` is not a count")?;
    Ok(IndexLayer { revision, writes })
}
