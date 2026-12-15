//! `SearchWriter::compact`.

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::search_writer::SearchWriter;
use ::shared_model::Node;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use search_sidecar::read_search_meta;
use search_sidecar::DocTier;

impl SearchWriter {
    /// Fold the delta tier into a new base: a `rebuild` from `nodes`, which must be every node the store holds now
    /// (the caller reads them from the store; the sidecar keeps no node columns to rebuild from). Readers move to the
    /// new base at their next generation check and load it whole, so a caller compacts when the delta has grown
    /// (`needs_compact`: the design's ~2% of the nodes) or the index is idle, not after every sync.
    ///
    /// Unlike `rebuild`, which drops a batch left open, this refuses to run inside one: a compaction between
    /// `begin` and `commit` would silently drop that batch's writes.
    pub fn compact(&mut self, nodes: &[Node]) -> Result<(), String> {
        if self.batch.is_some() {
            return Err("search sidecar: compact inside an open batch".to_string());
        }
        self.rebuild(nodes)
    }
}

/// The delta's bound as a share of the live nodes: the design's ~2% (search-core-design.md, "compact() folds delta
/// into a new base when the delta passes ~2% of N"), in hundredths.
const DELTA_PERCENT: u64 = 2;

/// The fewest rows outside the base that ever call for a compaction. A small corpus's 2% is a handful of nodes, and
/// rebuilding the base for those costs more than the reader's sets they add (`load_tier_sets` reads every such row).
const DELTA_FLOOR: u64 = 1_000;

impl SearchWriter {
    /// Whether the delta tier has outgrown its bound, so the caller should `compact` (between batches, from every
    /// node the store holds): the `search_docs` rows outside the base tier (live in the delta, or retired) number more
    /// than `DELTA_PERCENT` of the live nodes and more than `DELTA_FLOOR`. Those rows are what every reader reloads
    /// when the delta changes, so they, not the delta's postings, are the cost the bound keeps down.
    ///
    /// `false` with no sidecar or no corpus yet. With the writer's connections open it reads through them; with none
    /// open (no write since `open`, or after `discard` or a failed commit) it reads the sidecar read-only
    /// (`admit_writer_sidecar`), which creates no sidecar; its only write to it is SQLite's crash recovery of a hot
    /// `-journal`, and an empty `-wal` and `-shm` may appear beside it. An error is a sidecar read that
    /// failed, or a sidecar a newer Tessera wrote.
    pub fn needs_compact(&self) -> Result<bool, String> {
        match self.handles.as_ref() {
            Some(handles) => delta_outgrown(handles.rows.as_ref()),
            None => match admit_writer_sidecar(&self.sidecar)? {
                Some(storage) => delta_outgrown(storage.row_store().as_ref()),
                None => Ok(false),
            },
        }
    }
}

/// Whether the sidecar `rows` reads holds more rows outside the base than the bound allows (`needs_compact`).
fn delta_outgrown(rows: &dyn RowStore) -> Result<bool, String> {
    let Some(meta) = read_search_meta(rows)? else {
        return Ok(false);
    };
    let not_base = StoragePredicate::Neq(
        Column::new("search_docs", "tier"),
        TypedValue::Int(DocTier::Base as i64),
    );
    let outside =
        rows.count("search_docs", Some(&not_base))
            .map_err(|err| format!("search sidecar: counting the delta: {err}"))? as u64;
    let live = u64::try_from(meta.documents).unwrap_or(0);
    Ok(outside > DELTA_FLOOR && outside * 100 > live * DELTA_PERCENT)
}
