//! Validate each extension independently in JavaScript Object.entries order for normalized-key collisions.

use std::collections::HashMap;

use shared_model::Language;
use source_data::JsonKind;
use source_data::JsonValue;

use super::config_property::config_property;
use super::normalize_ext_key::normalize_ext_key;
use super::ordered_properties::ordered_properties;
use super::supported_language::supported_language;
use crate::liquid::json::js_value_string::render_value;
use source_data::PROJECT_CONFIG_FILENAME;

pub(super) fn extract_extensions(parsed: &[JsonValue], warnings: &mut Vec<String>) -> HashMap<String, Language> {
    let Some(index) = parsed.last().and_then(|root| config_property(&root.kind, "extensions")) else {
        return HashMap::new();
    };
    let JsonKind::Object(extensions) = &parsed[index].kind else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    for (raw_units, value) in ordered_properties(extensions) {
        let raw_key = String::from_utf16_lossy(raw_units);
        let Some(key) = normalize_ext_key(&raw_key) else {
            warnings.push(format!(
                "Ignoring extension mapping in {PROJECT_CONFIG_FILENAME}: \"{raw_key}\" is not a valid file extension"
            ));
            continue;
        };
        let Some(language) = (match &parsed[value].kind {
            JsonKind::String(units) => supported_language(&String::from_utf16_lossy(units)),
            _ => None,
        }) else {
            warnings.push(format!(
                "Ignoring extension \"{raw_key}\" in {PROJECT_CONFIG_FILENAME}: \"{}\" is not a supported language",
                render_value(parsed, value, usize::MAX)
            ));
            continue;
        };
        out.insert(key, language);
    }
    out
}
