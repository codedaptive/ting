//! Product-shared code: the shared data model (CodeGraph's `src/types.ts`),
//! git and path helpers,
//! and utilities.

#[macro_use]
mod string_enum;
mod edge;
mod edge_kind;
mod extraction_error;
mod extraction_result;
pub mod file_access;
mod file_identity;
mod file_level_languages;
mod file_record;
mod gitignore_rules;
mod go_package_clause;
mod gitignore_rules_ancestor_ignored;
mod gitignore_rules_from_lines;
mod gitignore_rules_ignores;
mod gitignore_rules_unignores;
mod implicit_record_accessor_doc;
mod index_health;
pub mod is_declaration_file;
pub mod is_generated_file;
pub mod is_minified_content;
pub mod is_test_file;
mod declared_test_scope;
pub use declared_test_scope::{is_declared_test, mark_test_entry, DeclaredTests};
pub mod is_test_path;
pub mod iso_utc;
pub mod js_number_string;
pub mod language;
mod language_default;
mod lineage;
pub mod locale_compare;
mod missing_symbols;
mod missing_symbols_kind;
mod node;
pub mod node_kind;
pub mod owner_only;
mod pair_reindexed_nodes;
pub mod posix_basename;
pub mod posix_normalize;
mod program_name;
mod unattended_program_name;
mod provenance;
mod reference_kind;
mod resurrect_ref_from_dropped_edge;
pub mod sensitive_path;
mod severity;
mod stop_requested;
mod unresolved_reference;
mod unresolved_reference_default;
pub mod utf16_prefix;
mod visibility;
pub mod git;
#[cfg(any(test, feature = "test-support"))]
pub mod test_pids;
#[cfg(any(test, feature = "test-support"))]
pub mod test_repo;
#[doc(hidden)]
pub mod test_support;
pub use edge::Edge;
pub use edge_kind::EdgeKind;
pub use extraction_error::ExtractionError;
pub use extraction_result::ExtractionResult;
pub use file_access::{
    empty_if_missing, held_children, read_text, DirEntry, DirListing, DirState, EntryKind, FileIdentity, FileMetadata,
    FileRead, FileRequest, FileSource, FileSourceError, HeldPaths, LinkTarget, RevisionFileSource, UnnamedEntry,
};
pub use file_identity::file_identity;
pub use file_level_languages::FILE_LEVEL_LANGUAGES;
pub use file_record::FileRecord;
pub use gitignore_rules::GitignoreRules;
pub use go_package_clause::go_package_clause;
pub use implicit_record_accessor_doc::IMPLICIT_RECORD_ACCESSOR_DOC;
pub use index_health::IndexHealth;
pub use is_declaration_file::is_declaration_file;
pub use is_generated_file::is_generated_file;
pub use is_minified_content::is_minified_content;
pub use is_test_file::is_test_file;
pub use is_test_path::is_test_path;
pub use iso_utc::iso_utc;
pub use js_number_string::js_number_string;
pub use language::Language;
pub use lineage::{lineage_within_ceiling, LINEAGE_LEVEL_CEILING};
pub use locale_compare::locale_compare;
pub use missing_symbols::missing_symbols;
pub use missing_symbols_kind::MissingSymbols;
pub use node::Node;
pub use node_kind::NodeKind;
pub use owner_only::create_owner_only_dir_all;
pub use pair_reindexed_nodes::pair_reindexed_nodes;
pub use posix_basename::posix_basename;
pub use posix_normalize::posix_normalize;
pub use program_name::PROGRAM_NAME;
pub use unattended_program_name::UNATTENDED_PROGRAM_NAME;
pub use provenance::Provenance;
pub use reference_kind::ReferenceKind;
pub use resurrect_ref_from_dropped_edge::resurrect_ref_from_dropped_edge;
pub use sensitive_path::{
    sensitive_directory_refusal, sensitive_directory_refusal_with_home, unsafe_index_root_reason, validate_project_path,
    validate_project_path_with_home,
};
pub use severity::Severity;
pub use stop_requested::stop_requested;
pub use unresolved_reference::UnresolvedReference;
pub use utf16_prefix::utf16_prefix;
pub use visibility::Visibility;
#[cfg(test)]
mod declared_test_scope_tests;
#[cfg(test)]
mod edge_kind_tests;
#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod extraction_error_tests;
#[cfg(test)]
mod extraction_result_tests;
#[cfg(test)]
mod go_package_clause_tests;
#[cfg(test)]
mod file_identity_tests;
#[cfg(test)]
mod file_level_languages_tests;
#[cfg(test)]
mod file_record_tests;
#[cfg(test)]
mod gitignore_rules_ancestor_ignored_tests;
#[cfg(test)]
mod gitignore_rules_from_lines_tests;
#[cfg(test)]
mod gitignore_rules_ignores_tests;
#[cfg(test)]
mod gitignore_rules_tests;
#[cfg(test)]
mod gitignore_rules_unignores_tests;
#[cfg(test)]
mod index_health_tests;
#[cfg(test)]
mod is_declaration_file_tests;
#[cfg(test)]
mod is_generated_file_tests;
#[cfg(test)]
mod is_minified_content_tests;
#[cfg(test)]
mod is_test_file_tests;
#[cfg(test)]
mod is_test_path_tests;
#[cfg(test)]
mod iso_utc_tests;
#[cfg(test)]
mod js_number_string_tests;
#[cfg(test)]
mod language_default_tests;
#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod locale_compare_tests;
#[cfg(test)]
mod missing_symbols_tests;
#[cfg(test)]
mod missing_symbols_kind_tests;
#[cfg(test)]
mod node_kind_tests;
#[cfg(test)]
mod node_tests;
#[cfg(test)]
mod pair_reindexed_nodes_tests;
#[cfg(test)]
mod posix_basename_tests;
#[cfg(test)]
mod posix_normalize_tests;
#[cfg(test)]
mod program_name_tests;
#[cfg(test)]
mod unattended_program_name_tests;
#[cfg(test)]
mod provenance_tests;
#[cfg(test)]
mod reference_kind_tests;
#[cfg(test)]
mod resurrect_ref_from_dropped_edge_tests;
#[cfg(test)]
mod severity_tests;
#[cfg(test)]
mod stop_requested_tests;
#[cfg(test)]
mod string_enum_tests;
#[cfg(test)]
mod test_repo_tests;
#[cfg(test)]
mod unresolved_reference_default_tests;
#[cfg(test)]
mod unresolved_reference_tests;
#[cfg(test)]
mod utf16_prefix_tests;
#[cfg(test)]
mod visibility_tests;
