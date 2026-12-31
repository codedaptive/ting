use std::path::Path;

use ::repo_state::ChangesSinceIndexOptions;
use ::repo_state::PendingChangeCounts;
use ::store::Store;
use ::store::StoreError;
use ::tool_support::project::stat_index;
use ::tool_support::project::IndexedProject;

use super::read_status_changes::read_status_changes;
use super::{StatusFacts, StatusLineage};

pub(super) fn read_status_facts_with_measure(
    project: &IndexedProject,
    lineage: &StatusLineage,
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
        let last_indexed_ms = store.last_indexed_at()?;
        let build = ::index::read_index_build_facts(store)?;
        Ok(StatusFacts {
            files: counts.files,
            nodes: counts.nodes,
            edges: counts.edges,
            db_bytes: stat_index(project.db_path()).db_bytes,
            last_indexed_ms,
            changes: read_status_changes(project, measure),
            search_sidecar: project.search_sidecar_present(),
            pending_references: counts.pending_references,
            nodes_by_kind,
            files_by_language,
            running_version: env!("CARGO_PKG_VERSION").to_string(),
            running_extraction_version: ::extract_base::EXTRACTION_VERSION,
            parsed_by_language: ::extract_base::parsed_by_language(store.parsed_file_counts()?),
            built_with_version: build.built_with_version,
            built_with_extraction_version: build.built_with_extraction_version,
            reindex_recommended: build.stale,
            lineage: lineage.clone(),
        })
    };
    read().map_err(|err| err.to_string())
}
