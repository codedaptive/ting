//! `read_status_facts_with_measure`: read status facts with a supplied changes measurement.

use std::path::Path;

use repo_state_freshness::ChangesSinceIndexOptions;
use repo_state_freshness::PendingChangeCounts;
use ::store::Store;
use ::store::StoreError;
use ::tool_support::project::stat_index;
use ::tool_support::project::IndexedProject;

use super::read_status_changes::read_status_changes;
use super::status_facts::StatusFacts;

/// Read counts, named groups, files with symbols per language, database size, latest indexing time and sidecar
/// availability from `project`, with the running binary's package version and extraction version, and the index build
/// stamps (the version and extraction version it was built with, and whether a re-index is recommended).
/// The measurement receives the open project's root, reader, the project's ccting.json scan and the default bound
/// and clock through `read_status_changes`, at most once per call (`FnMut`, so a retried one-state read can call it
/// again); its errors mean unknown changes, while other store errors keep their text.
pub fn read_status_facts_with_measure(
    project: &IndexedProject,
    measure: impl FnMut(
        &Path,
        &Store,
        &ChangesSinceIndexOptions<'_>,
    ) -> Result<Option<PendingChangeCounts>, StoreError>,
) -> Result<StatusFacts, String> {
    let read = || -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let counts = store.counts()?;
        let mut nodes_by_kind: Vec<(String, usize)> = store
            .node_kind_counts()?
            .into_iter()
            .map(|(kind, n)| (kind.as_str().to_string(), n))
            .collect();
        nodes_by_kind.sort();
        let mut files_by_language: Vec<(String, usize)> = store
            .file_language_counts()?
            .into_iter()
            .map(|(language, n)| (language.as_str().to_string(), n))
            .collect();
        files_by_language.sort();
        // Project only the latest timestamp: status must not scan or decode whole file records for this value.
        let last_indexed_ms = store.last_indexed_at()?;
        // The light read: the index's metadata stamps and its last-indexed time, no file records, as the fork's MCP
        // status reads `getIndexBuildInfo` and `isIndexStale` (`4fdda779`, `src/mcp/tools.ts`:9532-9533).
        let build = ::index::read_index_build_facts(store)?;
        Ok(StatusFacts {
            files: counts.files,
            nodes: counts.nodes,
            edges: counts.edges,
            db_bytes: stat_index(project.db_path()).db_bytes,
            last_indexed_ms,
            changes: read_status_changes(project, measure),
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            pending_references: counts.pending_references,
            nodes_by_kind,
            files_by_language,
            running_version: env!("CARGO_PKG_VERSION").to_string(),
            running_extraction_version: ::extract_base::EXTRACTION_VERSION,
            parsed_by_language: ::extract_base::parsed_by_language(store.parsed_file_counts()?),
            built_with_version: build.built_with_version,
            built_with_extraction_version: build.built_with_extraction_version,
            reindex_recommended: build.stale,
        })
    };
    read().map_err(|err| err.to_string())
}
