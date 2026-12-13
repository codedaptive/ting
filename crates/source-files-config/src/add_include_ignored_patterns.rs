//! Plain JSON read/merge/write for explicit includeIgnored opt-in, preserving UTF-16 string contents and keys.
//! Unrelated numbers and property order follow JSON.parse/JSON.stringify semantics, not their original spelling.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use source_files_liquid::json::parse_json;
use source_files_liquid::json::JsonKind;
use source_files_liquid::json::JsonValue;

use source_files_validation::config_property;
use crate::lock_config_cache::lock_config_cache;
use source_files_validation::stringify_config;
use source_files_validation::PROJECT_CONFIG_FILENAME;

/// Add patterns exactly as given, preserving existing strings (including blanks and duplicates), dropping nonstrings.
/// Write JavaScript-compatible two-space pretty JSON with a newline even if nothing is added. Invalid strict JSON
/// is left intact with `InvalidData`; read failures create a fresh object and write failures propagate.
/// A successful write invalidates every root's cache. Returns the number actually added.
pub fn add_include_ignored_patterns(root: &Path, patterns: &[String]) -> io::Result<usize> {
    let mut cache = lock_config_cache();
    let file = root.join(PROJECT_CONFIG_FILENAME);
    let mut values = match fs::read(&file) {
        Ok(bytes) => parse_json(&String::from_utf8_lossy(&bytes).encode_utf16().collect::<Vec<_>>(), false)
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{PROJECT_CONFIG_FILENAME} is not valid JSON — fix it by hand, then re-run."),
            ))?,
        Err(_) => Vec::new(),
    };
    // The arena's root is last and has no incoming edges, so it can be reattached after the new array's children.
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
    // Reuse the writer's guard to keep in-process loaders blocked until invalidation.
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
