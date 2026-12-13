//! Disk access for project settings, discovery and bounded reads.

mod disk;
mod project;
pub use disk::DiskSource;

mod language;
pub use language::{detect_language, is_source_file};

mod env_index_folder;
mod root_relative_path;

pub use env_index_folder::env_index_folder;
pub use root_relative_path::root_relative_path;

mod parse_config;

pub use parse_config::parse_config;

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

mod build_scope_ignore;
mod build_scope_ignore_with;
mod git_visible_files;
mod listed_under_other_case;
mod scan_directory;
mod scan_directory_with_options;
mod would_index;
mod would_index_all;

pub use build_scope_ignore::build_scope_ignore;
pub use scan_directory::scan_directory;
pub use scan_directory_with_options::scan_directory_with_options;
pub use would_index::would_index;
pub use would_index_all::would_index_all;

mod collect_included_files;
mod count_unheld_ignored;
mod scan_directory_walk;
