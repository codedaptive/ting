use super::status_facts::StatusFacts;
use ::index::IndexBuildFacts;

pub(crate) fn with_build_facts(facts: StatusFacts, build: IndexBuildFacts, last_indexed_ms: Option<i64>) -> StatusFacts {
    StatusFacts {
        index_state: build.state,
        built_with_version: build.built_with_version,
        built_with_extraction_version: build.built_with_extraction_version,
        reindex_recommended: build.stale,
        last_indexed_ms,
        ..facts
    }
}
