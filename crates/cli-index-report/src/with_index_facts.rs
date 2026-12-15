//! `with_index_facts`: folds the index's status facts into `StatusFacts`.

use super::status_facts::StatusFacts;
use ::index_status::IndexStatusFacts;

/// `facts` with the index's state, build stamps, re-index advice, framework changes and health taken from `index`;
/// every other field passes through. `index.stale` is not carried: `reindex_recommended` already includes it.
pub fn with_index_facts(facts: StatusFacts, index: IndexStatusFacts) -> StatusFacts {
    StatusFacts {
        index_state: index.state,
        built_with_version: index.built_with_version,
        built_with_extraction_version: index.built_with_extraction_version,
        reindex_recommended: index.reindex_recommended,
        frameworks_changed: index.frameworks_changed,
        health: index.health,
        ..facts
    }
}
