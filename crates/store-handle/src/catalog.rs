use crate::Store;
use graph_api::CatalogReads;
use graph_api::IndexLayer;
use graph_api::LayerStamps;
use graph_data::CatalogNode;
use graph_data::GraphError;
use graph_data::LayerId;
use graph_data::LayerState;
use store_jobs::read_settled;
use store_kit::StoreError;
use store_revisions::read_revision;
use store_schema::COPIED_IN_KEY;
use store_schema::INDEXED_AT_COMMIT_KEY;
use store_types::StateRead;

impl Store {
    /// A counter that moves on with each committed write transaction whose work changed a node, edge, reference or
    /// search-count row, or a file row in a column other than `size` and `modified_at` (`ChangeCountingRows`
    /// decides). A stat-only refresh of a file, a delete that matched nothing, a rolled-back or failed commit and
    /// `set_metadata` leave it where it was. 0 on a store no such write has committed to. A reader sees each
    /// commit's value from its next call.
    ///
    /// Equal values mean no index row changed in between; the value itself means nothing else (the first change
    /// starts it from the clock, see `bump_counter`). One primary-key read.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the overlay's own counter, after the
    /// pin check (`IndexLayer for LayeredStore`).
    pub fn content_revision(&self) -> Result<u64, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(layer.content_revision()?);
        }
        self.db().content_revision()
    }

    /// A counter that moves on with every committed `Database::write_transaction`, whether or not it changed a row:
    /// each `write_batch`, `replace_file_rows`, `delete_file_rows`, `delete_edges_by_id`,
    /// `replace_edges_with_references`, `park_references`, `requeue_parked_references`,
    /// `requeue_parked_references_by_language`, `requeue_retryable_parked_references`, `delete_references_by_row_id`,
    /// `persist_resolve_batch`, `replace_synthesized_edges`, `fill_search_counts`, `finish_index_job` and
    /// `finish_index_job_removing` that commits.
    /// A rolled-back or failed commit does not move it; `set_metadata` and `begin_index_job` do not either (they are
    /// not write transactions). 0 on a store no write has committed to. A reader sees each commit's value from its
    /// next call.
    ///
    /// Equal values mean no write committed in between; the value itself means nothing else (the first commit
    /// starts it from the clock, see `bump_counter`). One primary-key read. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the overlay's own counter while its pin is current (`IndexLayer for
    /// LayeredStore`).
    pub fn revision(&self) -> Result<u64, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(layer.revision()?);
        }
        self.db().revision()
    }

    /// At most `limit` nodes with a `row_id` above `after_row_id`, in `row_id` order, each with only its catalog
    /// columns (`CatalogNode`). Start at 0 (every row id is positive) and pass the last `row_id` of each page to
    /// get the next; an empty page is the end. A keyset seek on the unique index on `row_id`, so each page costs its
    /// own rows whatever its position, and the whole catalog never sits in one allocation.
    ///
    /// The pages are separate reads, not one snapshot: a write committed between two pages shows in the later
    /// ones. A caller that needs one consistent catalog compares `Store::revision` before the first page and
    /// after the last, and reads again if it moved.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`CatalogReads for LayeredStore`).
    pub fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(CatalogReads::node_catalog_after(layer, after_row_id, limit)?);
        }
        store_reads::node_catalog_after(self.db(), after_row_id, limit)
    }

    /// The nodes of the file at `file_path`, in `row_id` order, each with only its catalog columns: the rows a
    /// search index replaces when that file is indexed again. Empty for a path with no nodes.
    pub fn node_catalog_of_file(&self, file_path: &str) -> Result<Vec<CatalogNode>, StoreError> {
        store_reads::node_catalog_of_file(self.db(), file_path)
    }
}

/// On an overlay write handle (`LayeredStore::into_store`), the stack's stamps (`LayerStamps for LayeredStore`).
/// Otherwise one entry from this store's own rows: its revision counter (0 before any commit), its state and its
/// copied-in mark.
impl LayerStamps for Store {
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, GraphError> {
        if let Some(layer) = self.layer() {
            return layer.layer_stamps();
        }
        let state = LayerState {
            layer: LayerId::new(self.path()),
            recorded_revision: self.metadata(INDEXED_AT_COMMIT_KEY)?,
            writes: self.write_count()?,
            completion: self.completion()?,
        };
        Ok(vec![(
            read_revision(self.db().rows().as_ref())?.unwrap_or(0),
            state,
            self.metadata(COPIED_IN_KEY)?.is_some(),
        )])
    }
}

impl Store {
    /// Run `read` on this store so every row it uses comes from one state (server spec rule 54): a write that commits
    /// while it reads is not in its answer, and the next call sees it. A bracket of stamp reads (`read_settled`),
    /// since the store has no read snapshot: it takes no writer lock and writes nothing, so it works on a reader.
    /// `read` may run up to `STATE_READ_TRIES` times. On an overlay write handle the states are the stack's, top
    /// layer first.
    pub fn read_one_state<T>(
        &self,
        mut read: impl FnMut(&Store) -> Result<T, StoreError>,
    ) -> Result<StateRead<T>, StoreError> {
        read_settled(|| Ok(self.layer_stamps()?), || read(self))
    }
}

/// The layer is the store's database file; each stamp calls the inherent method of the same name.
impl IndexLayer for Store {
    fn layer_id(&self) -> LayerId {
        LayerId::new(Store::path(self))
    }

    fn revision(&self) -> Result<u64, GraphError> {
        Ok(Store::revision(self)?)
    }

    fn content_revision(&self) -> Result<u64, GraphError> {
        Ok(Store::content_revision(self)?)
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, GraphError> {
        Ok(Store::last_indexed_at(self)?)
    }
}
