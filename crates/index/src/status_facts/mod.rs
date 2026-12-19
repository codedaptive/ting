//! The facts `status` reports about the index: how the last run ended, which build made it, whether a re-index is
//! recommended, and which files are missing their symbols. `read_index_build_facts` is the light read of the first
//! two and of `stale` (the part of the third that is not a framework change) from metadata alone;
//! `read_index_status_facts` adds framework changes and file health.

mod assemble_index_build_facts;
mod assemble_index_status_facts;
mod framework_changes;
mod framework_changes_since;
mod framework_memo;
mod frameworks_at_index_key;
mod frameworks_detected_now;
mod frameworks_since_index_key;
mod index_build_facts;
mod index_health;
mod index_state;
mod index_state_key;
mod index_status_facts;
mod is_index_stale;
mod memoized_framework_names;
mod not_indexed_ignored_data_key;
mod not_indexed_ignored_paths_key;
mod not_indexed_passed_over_data_key;
mod not_indexed_passed_over_key;
mod parse_extraction_version;
mod parse_index_state;
mod read_index_build_facts;
mod read_index_status_facts;
mod resolver_frameworks_at_index_key;
mod status_facts_inputs;
mod with_root_memo;
pub use framework_changes::FrameworkChanges;
pub use frameworks_at_index_key::FRAMEWORKS_AT_INDEX_KEY;
pub use frameworks_since_index_key::FRAMEWORKS_SINCE_INDEX_KEY;
pub use index_build_facts::IndexBuildFacts;
pub use index_state::IndexState;
pub use index_state_key::INDEX_STATE_KEY;
pub use index_status_facts::IndexStatusFacts;
pub use not_indexed_ignored_data_key::NOT_INDEXED_IGNORED_DATA_KEY;
pub use not_indexed_ignored_paths_key::NOT_INDEXED_IGNORED_PATHS_KEY;
pub use not_indexed_passed_over_data_key::NOT_INDEXED_PASSED_OVER_DATA_KEY;
pub use not_indexed_passed_over_key::NOT_INDEXED_PASSED_OVER_KEY;
pub use read_index_build_facts::read_index_build_facts;
pub use read_index_status_facts::read_index_status_facts;
pub use resolver_frameworks_at_index_key::RESOLVER_FRAMEWORKS_AT_INDEX_KEY;
pub(crate) use {
    assemble_index_build_facts::assemble_index_build_facts,
    assemble_index_status_facts::assemble_index_status_facts, framework_changes_since::framework_changes_since,
    framework_memo::FrameworkMemo, frameworks_detected_now::frameworks_detected_now,
    memoized_framework_names::memoized_framework_names,
    index_health::index_health, is_index_stale::is_index_stale, parse_extraction_version::parse_extraction_version,
    parse_index_state::parse_index_state, status_facts_inputs::StatusFactsInputs,
    with_root_memo::with_root_memo,
};

#[cfg(test)]
mod parse_index_state_tests;
#[cfg(test)]
mod parse_extraction_version_tests;
#[cfg(test)]
mod is_index_stale_tests;
#[cfg(test)]
mod framework_changes_since_tests;
#[cfg(test)]
mod memoized_framework_names_tests;
#[cfg(test)]
mod with_root_memo_tests;
#[cfg(test)]
mod index_health_tests;
#[cfg(test)]
mod assemble_index_build_facts_tests;
#[cfg(test)]
mod assemble_index_status_facts_tests;
#[cfg(test)]
mod keys_tests;
