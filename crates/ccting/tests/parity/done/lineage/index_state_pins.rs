use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::stdout_json;

pub fn index_state_pins(raw: &str) -> Result<Vec<String>, String> {
    let answer = stdout_json(&split_raw(raw).stdout).ok_or("status answer is not JSON")?;
    let entries = answer["indexState"]
        .as_array()
        .filter(|entries| !entries.is_empty())
        .ok_or("no indexState list")?;
    let generation = entries[0].get("generation").ok_or("indexState entry 1 has no generation")?;
    let mut pins = vec![format!("generation {generation}")];
    for (at, entry) in entries.iter().enumerate().skip(1) {
        let n = at + 1;
        let field = |name: &str| {
            entry.get(name).map(text).ok_or_else(|| format!("indexState entry {n} has no {name}"))
        };
        let folder = field("folder")?;
        pins.push(format!("{folder} graph {}", field("graph")?));
    }
    Ok(pins)
}

fn text(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}
