//! Source discovery, content, language detection, limits and project settings.

pub use source_files_config::{
    add_include_ignored_patterns, clear_project_config_cache, load_deprioritize_patterns, load_exclude_patterns,
    load_extension_overrides, load_include_ignored_patterns, load_include_patterns, load_scan_config,
};
pub use source_files_content as content;
pub use source_files_content::*;
pub use source_files_cpp as cpp;
pub use source_files_discovery::{
    build_scope_ignore, scan_directory, scan_directory_with_options, would_index, would_index_all, IndexAnswer,
    ScopeIgnore,
};
pub use source_files_git::{discover_embedded_repo_roots, find_unindexed_ignored_repos, include_ignored_pattern_for};
pub use source_files_ignore::{build_default_ignore, DefaultIgnore};
pub use source_files_js as js;
pub use source_files_language::*;
pub use source_files_limits::*;
pub use source_files_liquid as liquid;
pub use source_files_pascal as pascal;
pub use source_files_paths::{is_index_folder, ScanConfig};
pub use source_files_validation::PROJECT_CONFIG_FILENAME;
pub use source_files_walk::ScanSkipStats;
