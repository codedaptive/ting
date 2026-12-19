use super::cold::{write_cold_edges, write_cold_files, write_cold_nodes, write_cold_references};
use super::max_node_row_id::max_node_row_id;
use super::{BatchReport, StoreBatch};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub fn write_cold_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        self.require_writer()?;
        if !self.supports_cold_resolved_write()? {
            return self.write_batch(batch);
        }
        let first_row_id = max_node_row_id(self.rows().as_ref())? + 1;
        self.merge_cold_shard(|shard| {
            let (nodes, nodes_skipped) = write_cold_nodes(shard, batch.nodes, first_row_id)?;
            let (edges, duplicate_edges) = write_cold_edges(shard, &[batch.edges])?[0];
            Ok(BatchReport {
                nodes,
                nodes_skipped,
                edges,
                duplicate_edges,
                references: write_cold_references(shard, batch.references, false)?,
                files: write_cold_files(shard, batch.files)?,
            })
        })
    }
}
