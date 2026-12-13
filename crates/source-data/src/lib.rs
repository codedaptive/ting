//! Values passed across source interfaces.

mod bounded_source;
mod index_answer;
mod index_answer_display;
mod max_source_file_size_bytes;
mod project_config_filename;
mod scan_config;
mod scan_config_default;
mod scan_skip_stats;
mod source_stat;

pub use bounded_source::BoundedSource;
pub use index_answer::IndexAnswer;
pub use max_source_file_size_bytes::MAX_SOURCE_FILE_SIZE_BYTES;
pub use project_config_filename::PROJECT_CONFIG_FILENAME;
pub use scan_config::ScanConfig;
pub use scan_skip_stats::ScanSkipStats;
pub use source_stat::SourceStat;
mod json_kind;
pub use json_kind::JsonKind;
mod json_value;
pub use json_value::JsonValue;
mod unique_paths;
pub use unique_paths::UniquePaths;
mod parsed_config;
mod unique_paths_insert;
pub use parsed_config::ParsedConfig;

/// Maximum number of ignored repositories offered for inclusion.
pub const UNINDEXED_IGNORED_REPO_HINT_CAP: usize = 100;

/// Folder used when no valid index directory is configured.
pub const DEFAULT_INDEX_FOLDER: &str = ".ccting";
