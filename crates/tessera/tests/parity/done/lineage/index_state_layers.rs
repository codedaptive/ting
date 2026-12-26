use serde_json::Value;

use crate::done::freshness::{split_raw, text_state};

pub fn index_state_layers(raw: &str, levels: usize) -> Result<(), String> {
    let parts = split_raw(raw);
    match serde_json::from_str::<Value>(&parts.stdout.join("\n")) {
        Ok(answer) if answer.is_object() => json_layers(&answer, levels),
        _ => {
            let n = text_state(&parts)?.layers.len();
            if n == levels { Ok(()) } else { Err(format!("{n} Index lines, want {levels}")) }
        }
    }
}

fn json_layers(answer: &Value, levels: usize) -> Result<(), String> {
    let entries = answer["indexState"].as_array().map_or(&[][..], Vec::as_slice);
    if entries.len() != levels {
        return Err(format!("indexState has {} layers, want {levels}", entries.len()));
    }
    if levels == 1 {
        return plain_entry(&entries[0]);
    }
    let own = |entry: &Value| entry.get("generation").is_some();
    let plain = |entry: &Value| levels == 1 && entry.get("graph").is_none();
    if entries.first().is_some_and(|first| !own(first) && !plain(first)) {
        return Err("indexState entry 1 is not the own layer".into());
    }
    match entries.iter().skip(1).position(own) {
        Some(at) => Err(format!("indexState entry {} is an own layer, want only the first", at + 2)),
        None => Ok(()),
    }
}

fn plain_entry(entry: &Value) -> Result<(), String> {
    let want = "want one plain entry at depth 1";
    for field in ["generation", "graph"] {
        if let Some(v) = entry.get(field) {
            return Err(format!("indexState entry 1 has {field} {v}, {want}"));
        }
    }
    match ["folder", "revision", "writes"]
        .into_iter()
        .find(|field| entry.get(field).is_none())
    {
        Some(field) => Err(format!("indexState entry 1 has no {field}, {want}")),
        None => Ok(()),
    }
}
