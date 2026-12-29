use super::{
    framework_changes_since, is_index_stale, parse_extraction_version, parse_index_state, IndexStatusFacts,
    StatusFactsInputs,
};

pub(crate) fn assemble_index_status_facts(
    inputs: StatusFactsInputs<'_>,
    current: u32,
    detected_now: impl FnOnce() -> Option<Vec<String>>,
) -> IndexStatusFacts {
    let built_with_extraction_version = parse_extraction_version(inputs.indexed_with_extraction_version);
    let stale = is_index_stale(inputs.last_indexed_at, built_with_extraction_version, current);
    let frameworks_changed =
        framework_changes_since(inputs.frameworks_since_index, inputs.resolver_frameworks_at_index, detected_now);
    IndexStatusFacts {
        state: parse_index_state(inputs.index_state),
        built_with_version: inputs.indexed_with_version.map(str::to_string),
        built_with_extraction_version,
        stale,
        reindex_recommended: stale || frameworks_changed.is_some(),
        frameworks_changed,
        health: inputs.health,
    }
}
