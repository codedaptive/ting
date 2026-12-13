//! Decode and validate settings without reading a file or printing diagnostics.

use crate::liquid::json::parse_json;
use extract_extensions::extract_extensions;
use extract_pattern_list::extract_pattern_list;
use source_data::JsonKind;

use shared_model::Language;
use source_data::ParsedConfig;

mod config_property;
mod config_warning;
mod extract_extensions;
mod extract_pattern_list;
mod inspect_config_string;
mod merge_patterns;
mod normalize_ext_key;
mod ordered_properties;
mod quote_json_string;
mod stringify_config;
mod supported_language;
mod trim_config_string;

pub use config_property::config_property;
pub use config_warning::config_warning;
pub use merge_patterns::merge_patterns;
pub use ordered_properties::ordered_properties;

/// Return validated fields and individual warnings. Invalid JSON has no snapshot.
pub fn decode_settings(bytes: &[u8]) -> Option<(ParsedConfig<Language>, Vec<String>)> {
    let parsed = parse_settings(bytes)?;
    if !parsed
        .last()
        .is_some_and(|root| matches!(root.kind, JsonKind::Object(_)))
    {
        return Some((ParsedConfig::default(), Vec::new()));
    }
    let mut warnings = Vec::new();
    let config = ParsedConfig {
        scan: crate::ScanConfig {
            overrides: extract_extensions(&parsed, &mut warnings),
            include_ignored: extract_pattern_list(&parsed, "includeIgnored", &mut warnings),
            exclude: extract_pattern_list(&parsed, "exclude", &mut warnings),
            include: extract_pattern_list(&parsed, "include", &mut warnings),
            ..Default::default()
        },
        deprioritize: extract_pattern_list(&parsed, "deprioritize", &mut warnings),
    };
    Some((config, warnings))
}

fn parse_settings(bytes: &[u8]) -> Option<Vec<source_data::JsonValue>> {
    let text = String::from_utf8_lossy(bytes);
    parse_json(&text.encode_utf16().collect::<Vec<_>>(), false)
}
