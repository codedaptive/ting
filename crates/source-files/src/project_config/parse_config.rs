use std::path::Path;

use ::shared::{FileRead, FileSource};

use crate::liquid::json::parse_json;
use crate::liquid::json::JsonKind;

use super::config_warning::config_warning;
use super::extract_extensions::extract_extensions;
use super::extract_pattern_list::extract_pattern_list;
use super::extract_watch::extract_watch;
use super::parsed_config::ParsedConfig;
use super::PROJECT_CONFIG_FILENAME;

pub(super) fn parse_config(files: &dyn FileSource, file: &Path) -> ParsedConfig {
    let Ok(FileRead { bytes: Some(bytes), .. }) = files.read_file(file, u64::MAX) else {
        return ParsedConfig::default();
    };
    let parsed = match parse_json(&String::from_utf8_lossy(&bytes).encode_utf16().collect::<Vec<_>>(), false) {
        Some(parsed) => parsed,
        None => {
            eprintln!("{}", config_warning(
                file,
                &format!("Ignoring {PROJECT_CONFIG_FILENAME}: not valid JSON"),
                Some("invalid JSON"),
            ));
            return ParsedConfig::default();
        }
    };
    if !parsed.last().is_some_and(|root| matches!(root.kind, JsonKind::Object(_))) {
        return ParsedConfig::default();
    }
    let mut warnings = Vec::new();
    let config = ParsedConfig {
        extensions: extract_extensions(&parsed, &mut warnings),
        include_ignored: extract_pattern_list(&parsed, "includeIgnored", &mut warnings),
        exclude: extract_pattern_list(&parsed, "exclude", &mut warnings),
        include: extract_pattern_list(&parsed, "include", &mut warnings),
        deprioritize: extract_pattern_list(&parsed, "deprioritize", &mut warnings),
        watch: extract_watch(&parsed),
    };
    for warning in warnings {
        eprintln!("{}", config_warning(file, &warning, None));
    }
    config
}
