//! Cache project settings and update the list of ignored paths to include.

mod add_include_ignored_patterns;
mod cache_entry;
mod clear_project_config_cache;
mod load_extension_overrides;
mod load_include_patterns;
mod load_parsed_config;
mod load_scan_config;
mod lock_config_cache;

pub use add_include_ignored_patterns::add_include_ignored_patterns;
pub use clear_project_config_cache::clear_project_config_cache;
pub use load_extension_overrides::load_extension_overrides;
pub use load_include_patterns::{
    load_deprioritize_patterns, load_exclude_patterns, load_include_ignored_patterns, load_include_patterns,
};
pub use load_scan_config::load_scan_config;
