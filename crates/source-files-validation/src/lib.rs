//! Decode and validate the project settings and report invalid fields.

mod config_property;
mod config_warning;
mod diagnostic_value_string;
mod extract_extensions;
mod extract_pattern_list;
mod inspect_config_string;
mod normalize_ext_key;
mod ordered_properties;
mod parse_config;
mod parsed_config;
mod project_config_filename;
mod quote_json_string;
mod stringify_config;
mod supported_language;
mod trim_config_string;

pub use config_property::config_property;
pub use parse_config::parse_config;
pub use parsed_config::ParsedConfig;
pub use project_config_filename::PROJECT_CONFIG_FILENAME;
pub use stringify_config::stringify_config;
