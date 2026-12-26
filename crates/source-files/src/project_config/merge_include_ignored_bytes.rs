use std::collections::HashSet;
use std::io;
use std::path::Path;

use ::shared::FileSourceError;

use crate::liquid::json::parse_json;
use crate::liquid::json::JsonKind;
use crate::liquid::json::JsonValue;

use super::config_property::config_property;
use super::stringify_config::stringify_config;
use super::PROJECT_CONFIG_FILENAME;

pub(super) fn merge_include_ignored_bytes(
    read: Result<Option<Vec<u8>>, FileSourceError>,
    file: &Path,
    patterns: &[String],
) -> io::Result<(Vec<u8>, usize)> {
    let mut values = config_values(read, file)?;
    let mut object = match values.pop() {
        Some(value) if matches!(value.kind, JsonKind::Object(_)) => value,
        Some(_) => return Err(invalid_config("is not a JSON object")),
        None => JsonValue { offset: 0, kind: JsonKind::Object(Vec::new()) },
    };
    let (mut merged, mut seen) = existing_patterns(&values, &object.kind)?;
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
    Ok((stringify_config(&values, root).into_bytes(), added))
}

fn config_values(
    read: Result<Option<Vec<u8>>, FileSourceError>,
    file: &Path,
) -> io::Result<Vec<JsonValue>> {
    let cannot_read = |kind, cause: &str| {
        io::Error::new(kind, format!("cannot read {}: {cause}", file.display()))
    };
    match read {
        Err(FileSourceError::NotFound) => Ok(Vec::new()),
        Ok(Some(bytes)) => parse_json(&String::from_utf8_lossy(&bytes).encode_utf16().collect::<Vec<_>>(), false)
            .ok_or_else(|| invalid_config("is not valid JSON")),
        Ok(None) => Err(cannot_read(io::ErrorKind::InvalidInput, "not read whole")),
        Err(FileSourceError::NotAFile) => {
            Err(cannot_read(io::ErrorKind::InvalidInput, "not a regular file"))
        }
        Err(FileSourceError::NotADirectory) => {
            Err(cannot_read(io::ErrorKind::InvalidInput, "a parent is not a directory"))
        }
        Err(FileSourceError::NotALink) => Err(cannot_read(io::ErrorKind::InvalidInput, "not a link")),
        Err(FileSourceError::Io(msg)) => Err(cannot_read(io::ErrorKind::Other, &msg)),
    }
}

fn invalid_config(reason: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{PROJECT_CONFIG_FILENAME} {reason} — fix it by hand, then re-run."),
    )
}

fn existing_patterns(
    values: &[JsonValue],
    object: &JsonKind,
) -> io::Result<(Vec<usize>, HashSet<Vec<u16>>)> {
    let Some(index) = config_property(object, "includeIgnored") else {
        return Ok((Vec::new(), HashSet::new()));
    };
    let JsonKind::Array(items) = &values[index].kind else {
        return Err(invalid_config("includeIgnored is not an array"));
    };
    let mut seen = HashSet::new();
    for &index in items {
        if let JsonKind::String(units) = &values[index].kind {
            seen.insert(units.clone());
        }
    }
    Ok((items.clone(), seen))
}
