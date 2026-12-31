use ::shared::{Edge, FileRecord, Node, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use super::cold::{write_cold_edges, write_cold_files, write_cold_nodes, write_cold_references};
use super::cold_resolved_report::ColdResolvedReport;
use super::max_node_row_id::max_node_row_id;

impl Store {
    pub fn write_cold_resolved(
        &self,
        nodes: &[Node],
        extracted_edges: &[Edge],
        resolved_edges: &[Edge],
        failed_refs: &[UnresolvedReference],
        files: &[FileRecord],
    ) -> Result<ColdResolvedReport, StoreError> {
        self.require_writer()?;
        let first_row_id = max_node_row_id(self.rows().as_ref())? + 1;
        self.merge_cold_shard(|shard| {
            let (nodes, nodes_skipped) = write_cold_nodes(shard, nodes, first_row_id)?;
            let counts = write_cold_edges(shard, &[extracted_edges, resolved_edges])?;
            Ok(ColdResolvedReport {
                nodes,
                nodes_skipped,
                extracted_edges: counts[0].0,
                resolved_edges: counts[1].0,
                resolved_duplicate_edges: counts[1].1,
                failed_references: write_cold_references(shard, failed_refs, true)?,
                files: write_cold_files(shard, files)?,
            })
        })
    }
}
