//! `assemble_index_status_facts`: the index status facts from the stored values.

use crate::framework_changes_since::framework_changes_since;
use crate::index_health::index_health;
use crate::is_index_stale::is_index_stale;
use crate::parse_extraction_version::parse_extraction_version;
use crate::parse_index_state::parse_index_state;
use crate::index_status_facts::IndexStatusFacts;
use crate::status_facts_inputs::StatusFactsInputs;

/// The facts the fork's `codegraph status` reads (`4fdda779`, `src/index.ts`:1097-1117, 2184-2215, 2992-3013;
/// `src/bin/codegraph.ts`:1253,1322), with `current` as this build's extraction version. `detected_now` gives the
/// frameworks detected now; it is called only when `resolver_frameworks_at_index` holds a list of names.
pub(crate) fn assemble_index_status_facts(
    inputs: &StatusFactsInputs<'_>,
    current: u32,
    detected_now: impl FnOnce() -> Vec<String>,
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
        health: index_health(inputs.files),
    }
}
