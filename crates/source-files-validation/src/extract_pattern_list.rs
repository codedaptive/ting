//! The four pattern lists share validation; the fork spells the deprioritize warning's article differently.
//! Trim UTF-16 before converting to Rust String, where lone surrogates become U+FFFD.

use source_files_js::js_trim_units;
use source_files_liquid::json::JsonKind;
use source_files_liquid::json::JsonValue;

use crate::config_property::config_property;
use crate::project_config_filename::PROJECT_CONFIG_FILENAME;

pub(super) fn extract_pattern_list(parsed: &[JsonValue], key: &str, warnings: &mut Vec<String>) -> Vec<String> {
    let Some(raw) = parsed.last().and_then(|root| config_property(&root.kind, key)) else {
        return Vec::new();
    };
    let JsonKind::Array(entries) = &parsed[raw].kind else {
        warnings.push(format!(
            "Ignoring \"{key}\" in {PROJECT_CONFIG_FILENAME}: must be an array of gitignore-style patterns"
        ));
        return Vec::new();
    };
    let mut out = Vec::new();
    for &entry in entries {
        if let JsonKind::String(units) = &parsed[entry].kind {
            let trimmed = js_trim_units(units);
            if !trimmed.is_empty() {
                out.push(String::from_utf16_lossy(trimmed));
                continue;
            }
        }
        warnings.push(format!(
            "Ignoring {} \"{key}\" entry in {PROJECT_CONFIG_FILENAME}: every pattern must be a non-empty string",
            if key == "deprioritize" { "a" } else { "an" }
        ));
    }
    out
}
