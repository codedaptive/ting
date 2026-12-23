use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use ::shared::FileSource;

use crate::liquid::json::parse_json;
use crate::liquid::json::JsonKind;
use crate::liquid::json::JsonValue;

use super::config_property::config_property;
use super::lock_config_cache::lock_config_cache;
use super::stringify_config::stringify_config;
use super::PROJECT_CONFIG_FILENAME;

pub fn add_include_ignored_patterns_with(
    files: &dyn FileSource,
    root: &Path,
    patterns: &[String],
) -> io::Result<usize> {
    let mut cache = lock_config_cache();
    let file = root.join(PROJECT_CONFIG_FILENAME);
    let mut values = match files.read_file(&file, u64::MAX).ok().and_then(|read| read.bytes) {
        Some(bytes) => parse_json(&String::from_utf8_lossy(&bytes).encode_utf16().collect::<Vec<_>>(), false)
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{PROJECT_CONFIG_FILENAME} is not valid JSON — fix it by hand, then re-run."),
            ))?,
        None => Vec::new(),
    };
    let mut object = match values.pop() {
        Some(value) if matches!(value.kind, JsonKind::Object(_)) => value,
        _ => JsonValue { offset: 0, kind: JsonKind::Object(Vec::new()) },
    };
    let (mut merged, mut seen) = existing_patterns(&values, &object.kind);
    let mut added = 0;
    for pattern in patterns {
        let units: Vec<u16> = pattern.encode_utf16().collect();
        if seen.insert(units.clone()) {
            merged.push(values.len());
            values.push(JsonValue { offset: 0, kind: JsonKind::String(units) });
            added += 1;
        }
    }
    if let JsonKind::Object(properties) = &mut object.kind {
        properties.push(("includeIgnored".encode_utf16().collect(), values.len()));
    }
    values.push(JsonValue { offset: 0, kind: JsonKind::Array(merged) });
    let root = values.len();
    values.push(object);
    fs::write(&file, stringify_config(&values, root))?;
    cache.clear();
    Ok(added)
}

fn existing_patterns(values: &[JsonValue], object: &JsonKind) -> (Vec<usize>, HashSet<Vec<u16>>) {
    let Some(index) = config_property(object, "includeIgnored") else {
        return (Vec::new(), HashSet::new());
    };
    let JsonKind::Array(items) = &values[index].kind else {
        return (Vec::new(), HashSet::new());
    };
    let mut merged = Vec::new();
    let mut seen = HashSet::new();
    for &index in items {
        if let JsonKind::String(units) = &values[index].kind {
            merged.push(index);
            seen.insert(units.clone());
        }
    }
    (merged, seen)
}
