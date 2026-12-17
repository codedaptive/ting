//! Read project settings and report validation warnings.

use source_data::PROJECT_CONFIG_FILENAME;
use shared_model::ParsedConfig;
use source_model::config_warning;
use source_model::decode_settings;
use std::path::Path;

/// Read the project settings, falling back to defaults for missing or invalid input.
pub fn parse_config(file: &Path) -> ParsedConfig {
    let Ok(bytes) = std::fs::read(file) else {
        return ParsedConfig::default();
    };
    let Some((config, warnings)) = decode_settings(&bytes) else {
        eprintln!(
            "{}",
            config_warning(
                file,
                &format!("Ignoring {PROJECT_CONFIG_FILENAME}: not valid JSON"),
                Some("invalid JSON"),
            )
        );
        return ParsedConfig::default();
    };
    for warning in warnings {
        eprintln!("{}", config_warning(file, &warning, None));
    }
    config
}
