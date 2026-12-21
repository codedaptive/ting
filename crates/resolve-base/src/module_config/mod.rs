//! The module-config snapshot: what resolution read from each tsconfig, jsconfig, `go.mod`, Cargo manifest and Clang
//! compilation database when the index was stamped, so a later sync can tell which config edits move imports and
//! re-resolve the languages they govern (fork 4fdda779 src/resolution/index.ts:255-358).

mod cargo_manifest_fields;
mod changed_module_configs;
mod config_file_digest;
mod config_file_entry;
mod go_mod_module_path;
mod go_mod_walk_end;
mod module_config_digest;
mod module_config_entries;
mod module_config_languages;
mod module_config_metadata_key;
mod module_config_snapshot;
mod parse_module_config_snapshot;
mod record_reads;
mod recording_context;
mod recording_source;
mod resolved_module_config_snapshot;
mod resolved_module_config_snapshot_with_base;
mod sha256_prefix;
mod walk_to_go_module;
pub use changed_module_configs::changed_module_configs;
use config_file_digest::config_file_digest;
pub use config_file_entry::config_file_entry;
use go_mod_module_path::go_mod_module_path;
pub use go_mod_walk_end::GoModWalkEnd;
pub use module_config_digest::module_config_digest;
pub use module_config_entries::ModuleConfigEntries;
pub use module_config_languages::module_config_languages;
pub use module_config_metadata_key::MODULE_CONFIG_METADATA_KEY;
pub use module_config_snapshot::module_config_snapshot;
pub use parse_module_config_snapshot::parse_module_config_snapshot;
pub use resolved_module_config_snapshot::resolved_module_config_snapshot;
pub use resolved_module_config_snapshot_with_base::resolved_module_config_snapshot_with_base;
pub use walk_to_go_module::walk_to_go_module;
#[cfg(test)]
mod cargo_manifest_fields_tests;
#[cfg(test)]
mod changed_module_configs_tests;
#[cfg(test)]
mod config_file_digest_tests;
#[cfg(test)]
mod config_file_entry_tests;
#[cfg(test)]
mod go_mod_module_path_tests;
#[cfg(test)]
mod module_config_digest_tests;
#[cfg(test)]
mod module_config_entries_tests;
#[cfg(test)]
mod module_config_languages_tests;
#[cfg(test)]
mod module_config_metadata_key_tests;
#[cfg(test)]
mod module_config_snapshot_tests;
#[cfg(test)]
mod parse_module_config_snapshot_tests;
#[cfg(test)]
mod recording_context_tests;
#[cfg(test)]
mod recording_source_tests;
#[cfg(test)]
mod resolved_module_config_snapshot_tests;
#[cfg(test)]
mod resolved_module_config_snapshot_with_base_tests;
#[cfg(test)]
mod sha256_prefix_tests;
#[cfg(test)]
mod walk_to_go_module_tests;
