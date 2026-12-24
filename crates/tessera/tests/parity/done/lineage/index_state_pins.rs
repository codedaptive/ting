use serde_json::Value;

use crate::done::freshness::split_raw;

pub fn index_state_pins(raw: &str) -> Result<Vec<String>, String> {
    let answer: Value = serde_json::from_str(&split_raw(raw).stdout.join("\n"))
        .map_err(|_| "status answer is not JSON".to_owned())?;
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
