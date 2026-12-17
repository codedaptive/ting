use crate::{MemoryGraph, Result, Rows};
use graph_data::{GraphError, IndexCompletion, LayerState};
use graph_api::{IndexLayer, IndexStatusReads, LayerStamps};
use graph_data::status::*;
use std::sync::Arc;

impl MemoryGraph {
    /// Pin the supplied base beneath an already merged fixture.
    pub fn pin_base(&mut self, base: Arc<Self>) {
        let pin = base.rows().content;
        self.base = Some((base, pin));
    }

    pub(super) fn check_pin(&self) -> Result<()> {
        if let Some((base, pin)) = &self.base {
            let current = base.content_revision()?;
            if current != *pin {
                return Err(GraphError::StaleLayer { layer: self.layer_id(), pinned: Some(*pin), base: current });
            }
        }
        Ok(())
    }

    /// Mark all committed revisions as folded into the fixture.
    pub fn checkpoint(&self) {
        let mut rows = self.rows();
        rows.checkpoint = rows.revision;
    }
}

impl Rows {
    fn write_count(&self) -> Result<Option<u64>> {
        self.metadata.get(WRITE_COUNT_KEY).map(|(count, _)| {
            count.parse().map_err(|_| GraphError::InvalidRow(format!("invalid write count: {count}")))
        }).transpose()
    }

    fn completion(&self) -> Result<IndexCompletion> {
        if self.metadata.contains_key(INDEX_INCOMPLETE_KEY) {
            Ok(IndexCompletion::Incomplete)
        } else if self.write_count()?.is_some() {
            Ok(IndexCompletion::Complete)
        } else {
            Ok(IndexCompletion::Unrecorded)
        }
    }
}

impl IndexStatusReads for MemoryGraph {
    fn db_size_bytes(&self) -> u64 {
        // Count the fixed part of each live row, independent of allocation capacity.
        let rows = self.rows();
        let bytes = std::mem::size_of_val(&rows.nodes[..]) + std::mem::size_of_val(&rows.edges[..])
            + std::mem::size_of_val(&rows.references[..])
            + rows.files.len() * size_of::<shared_model::FileRecord>()
            + rows.metadata.iter().map(|(key, (value, _))| key.len() + value.len() + size_of::<i64>()).sum::<usize>();
        bytes as u64
    }

    fn wal_size_bytes(&self) -> u64 {
        // The memory log tracks one revision word per uncheckpointed commit.
        let rows = self.rows();
        (rows.revision - rows.checkpoint) * size_of::<u64>() as u64
    }

    fn completion(&self) -> Result<IndexCompletion> {
        self.check_pin()?;
        if self.base.is_none() {
            return self.rows().completion();
        }
        Ok(stack_completion(self.layer_stamps()?.into_iter().map(|(_, state, _)| state.completion)))
    }

    fn copied_in(&self) -> Result<bool> {
        self.check_pin()?;
        Ok(self.rows().metadata.contains_key(COPIED_IN_KEY))
    }
}

impl LayerStamps for MemoryGraph {
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>> {
        let rows = self.rows();
        let state = LayerState {
            layer: self.layer_id(),
            recorded_revision: rows.metadata.get(INDEXED_AT_COMMIT_KEY).map(|(s, _)| s.clone()),
            writes: rows.write_count()?.unwrap_or(0),
            completion: rows.completion()?,
        };
        let mut stamps = vec![(rows.revision, state, rows.metadata.contains_key(COPIED_IN_KEY))];
        if let Some((base, _)) = &self.base {
            stamps.extend(base.layer_stamps()?);
        }
        Ok(stamps)
    }
}
