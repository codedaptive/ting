//! Disk access for project settings, discovery and bounded reads.

mod disk;
pub use disk::DiskSource;

pub use source_files_config::{
    add_include_ignored_patterns, clear_project_config_cache, load_deprioritize_patterns, load_exclude_patterns,
    load_extension_overrides, load_include_ignored_patterns, load_include_patterns, load_scan_config,
};
pub use source_files_discovery::{
    build_scope_ignore, scan_directory, scan_directory_with_options, would_index, would_index_all,
};
pub use source_files_git::{discover_embedded_repo_roots, find_unindexed_ignored_repos};
pub use source_files_ignore::build_default_ignore;
pub use source_files_language::{detect_language, is_source_file};
pub use source_files_limits::{parse_timeout_ms, parse_within_budget, read_bounded_source, stat_of};

mod project;
