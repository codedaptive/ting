//! Masks in JSON status the paths (a temporary folder), the versions and extraction versions (they change with the
//! build), `lastIndexed` (the time of the write), the file sizes (SQLite's pages and checkpoint timing) and each
//! `indexState` entry's `folder` and `writes` (the server's catch-ups raise the count), so the CLI integration
//! tests can pin the rest of the answer. Null fields stay visible.
//! No sibling test: test support for the CLI integration tests, which prove it by reading through it.

use serde_json::Value;

pub(crate) fn masked_status_json(text: &str) -> String {
    let mut value: Value = serde_json::from_str(text.trim_end()).unwrap();
    for (key, replacement) in [
        ("version", "<version>"),
        ("projectPath", "<path>"),
        ("indexPath", "<path>"),
        ("lastIndexed", "<ts>"),
        ("dbSizeBytes", "<N>"),
        ("walSizeBytes", "<N>"),
    ] {
        mask_field(&mut value, key, replacement);
    }
    if let Some(index) = value.get_mut("index") {
        for (key, replacement) in [
            ("builtWithVersion", "<version>"),
            ("builtWithExtractionVersion", "<extraction>"),
            ("currentExtractionVersion", "<extraction>"),
        ] {
            mask_field(index, key, replacement);
        }
    }
    if let Some(Value::Array(states)) = value.get_mut("indexState") {
        for state in states {
            mask_field(state, "folder", "<path>");
            mask_field(state, "writes", "<N>");
        }
    }
    value.to_string()
}

fn mask_field(value: &mut Value, key: &str, replacement: &str) {
    if let Some(field) = value.get_mut(key) {
        if !field.is_null() {
            *field = Value::from(replacement);
        }
    }
}
