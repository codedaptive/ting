mod add_include_ignored_patterns;
mod add_include_ignored_patterns_with;
mod cache_entry;
mod clear_project_config_cache;
mod config_warning;
mod config_property;
mod ordered_properties;
mod quote_json_string;
mod stringify_config;
mod inspect_config_string;
mod inspect_config_context;
mod diagnostic_value_string;
mod extract_extensions;
mod extract_pattern_list;
mod extract_watch;
mod load_deprioritize_patterns;
mod load_exclude_patterns;
mod load_extension_overrides;
mod load_include_ignored_patterns;
mod load_include_patterns;
mod load_parsed_config;
mod load_parsed_config_with;
mod load_project_watch;
mod load_project_watch_with;
mod load_scan_config;
mod load_scan_config_with;
mod lock_config_cache;
mod merge_include_ignored_bytes;
mod normalize_ext_key;
mod parse_config;
mod parsed_config;
mod project_config_filename;
mod project_watch;
mod scan_config_from;
mod supported_language;
mod trim_config_string;
pub use add_include_ignored_patterns::add_include_ignored_patterns;
pub use add_include_ignored_patterns_with::add_include_ignored_patterns_with;
pub use clear_project_config_cache::clear_project_config_cache;
pub use load_deprioritize_patterns::load_deprioritize_patterns;
pub use load_exclude_patterns::load_exclude_patterns;
pub use load_extension_overrides::load_extension_overrides;
pub use load_include_ignored_patterns::load_include_ignored_patterns;
pub use load_include_patterns::load_include_patterns;
pub use load_project_watch::load_project_watch;
pub use load_project_watch_with::load_project_watch_with;
pub use load_scan_config::load_scan_config;
pub use load_scan_config_with::load_scan_config_with;
pub use project_config_filename::PROJECT_CONFIG_FILENAME;
pub use project_watch::ProjectWatch;
#[cfg(test)]
mod project_config_test_support;
#[cfg(test)]
mod config_property_tests;
#[cfg(test)]
mod ordered_properties_tests;
#[cfg(test)]
mod quote_json_string_tests;
#[cfg(test)]
mod stringify_config_tests;
#[cfg(test)]
mod inspect_config_string_tests;
#[cfg(test)]
mod inspect_config_context_tests;
#[cfg(test)]
mod add_include_ignored_patterns_tests;
#[cfg(test)]
mod add_include_ignored_patterns_with_tests;
#[cfg(test)]
mod clear_project_config_cache_tests;
#[cfg(test)]
mod config_warning_tests;
#[cfg(test)]
mod diagnostic_value_string_tests;
#[cfg(test)]
mod extract_extensions_tests;
#[cfg(test)]
mod extract_pattern_list_tests;
#[cfg(test)]
mod load_deprioritize_patterns_tests;
#[cfg(test)]
mod load_exclude_patterns_tests;
#[cfg(test)]
mod load_extension_overrides_tests;
#[cfg(test)]
mod load_include_ignored_patterns_tests;
#[cfg(test)]
mod load_include_patterns_tests;
#[cfg(test)]
mod load_parsed_config_tests;
#[cfg(test)]
mod load_parsed_config_with_tests;
#[cfg(test)]
mod load_project_watch_tests;
#[cfg(test)]
mod load_project_watch_with_tests;
#[cfg(test)]
mod load_scan_config_tests;
#[cfg(test)]
mod load_scan_config_with_tests;
#[cfg(test)]
mod scan_config_from_tests;
#[cfg(test)]
mod lock_config_cache_tests;
#[cfg(test)]
mod merge_include_ignored_bytes_tests;
#[cfg(test)]
mod normalize_ext_key_tests;
#[cfg(test)]
mod parse_config_tests;
#[cfg(test)]
mod supported_language_tests;
#[cfg(test)]
mod trim_config_string_tests;
