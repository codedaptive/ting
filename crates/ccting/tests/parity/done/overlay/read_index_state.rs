use serde_json::Value;

use super::LayerEntry;

pub fn read_index_state(text: &str) -> Result<Vec<LayerEntry>, String> {
    let doc: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let entries = doc.get("indexState").and_then(Value::as_array).ok_or_else(|| "no indexState list".to_string())?;
    entries.iter().enumerate().map(|(index, entry)| layer(index, entry)).collect()
}

fn layer(index: usize, entry: &Value) -> Result<LayerEntry, String> {
    let folder = entry
        .get("folder")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("indexState entry {index} has no string folder"))?;
    Ok(LayerEntry {
        folder: folder.to_string(),
        revision: entry.get("revision").and_then(Value::as_str).map(String::from),
        generation: entry.get("generation").and_then(Value::as_u64),
        graph: entry.get("graph").and_then(Value::as_str).map(String::from),
    })
}
