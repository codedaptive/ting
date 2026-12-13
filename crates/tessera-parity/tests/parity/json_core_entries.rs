//! The core entries of a JSON answer (the CLI's `-j` and blast's `-f json`).
use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::core_entry::CoreEntry;

/// One entry per object, at any depth, with a string `name` and either a string `filePath` and a number
/// `startLine` (search's `node`; callers' and impact's `targets`, `definitions`, `callers`, `affected`) or a string
/// `path` and a string `span` `L<a>-L<b>` (blast's `seeds`, `impacted`, `modules[].symbols`), read as (name, the
/// file, the first line). Any other object adds nothing but is searched.
pub fn json_core_entries(json: &Value) -> BTreeSet<CoreEntry> {
    let mut out = BTreeSet::new();
    collect(json, &mut out);
    out
}

fn collect(v: &Value, out: &mut BTreeSet<CoreEntry>) {
    match v {
        Value::Object(map) => {
            out.extend(entry(map));
            map.values().for_each(|child| collect(child, out));
        }
        Value::Array(items) => items.iter().for_each(|item| collect(item, out)),
        _ => {}
    }
}

fn entry(map: &Map<String, Value>) -> Option<CoreEntry> {
    let symbol = map.get("name")?.as_str()?;
    let (file, line) = match (map.get("filePath"), map.get("path")) {
        (Some(Value::String(file)), _) => (file, map.get("startLine")?.as_u64()?),
        (_, Some(Value::String(path))) => (path, span_start(map.get("span")?.as_str()?)?),
        _ => return None,
    };
    Some(CoreEntry { symbol: symbol.into(), file: file.clone(), line: u32::try_from(line).ok()? })
}

/// `a` of `L<a>-L<b>`.
fn span_start(span: &str) -> Option<u64> {
    let (start, end) = span.strip_prefix('L')?.split_once("-L")?;
    end.parse::<u64>().ok()?;
    start.parse().ok()
}
