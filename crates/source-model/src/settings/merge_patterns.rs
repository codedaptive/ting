use super::parse_settings;
use super::{config_property, stringify_config::stringify_config};
use source_data::{JsonKind, JsonValue, PROJECT_CONFIG_FILENAME};
use std::{collections::HashSet, io};

/// Add new patterns once, retaining existing strings and unrelated fields.
/// Missing settings start empty. Invalid strict JSON returns InvalidData.
pub fn merge_patterns(bytes: Option<&[u8]>, patterns: &[String]) -> io::Result<(String, usize)> {
    let mut values = match bytes {
        Some(bytes) => parse_settings(bytes).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{PROJECT_CONFIG_FILENAME} is not valid JSON — fix it by hand, then re-run."),
            )
        })?,
        None => Vec::new(),
    };
    // The arena's root is last and has no incoming edges, so it can be reattached after the new array's children.
    let mut object = match values.pop() {
        Some(value) if matches!(value.kind, JsonKind::Object(_)) => value,
        _ => JsonValue {
            offset: 0,
            kind: JsonKind::Object(Vec::new()),
        },
    };
    let (mut merged, mut seen) = existing_patterns(&values, &object.kind);
    let mut added = 0;
    for pattern in patterns {
        let units: Vec<u16> = pattern.encode_utf16().collect();
        if seen.insert(units.clone()) {
            merged.push(values.len());
            values.push(JsonValue {
                offset: 0,
                kind: JsonKind::String(units),
            });
            added += 1;
        }
    }
    if let JsonKind::Object(properties) = &mut object.kind {
        properties.push(("includeIgnored".encode_utf16().collect(), values.len()));
    }
    values.push(JsonValue {
        offset: 0,
        kind: JsonKind::Array(merged),
    });
    let root = values.len();
    values.push(object);
    Ok((stringify_config(&values, root), added))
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
