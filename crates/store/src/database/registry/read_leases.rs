use persistence_kit::RowStore;

use super::ordered::ordered;
use super::read_holder::read_holder;
use super::{LeaseRecord, LeasedStore, OwnLayerKey};
use crate::row::read::{integer, optional_text, text};
use crate::row::{KitRow, RowError};
use crate::StoreError;

pub(super) fn read_leases(rows: &dyn RowStore) -> Result<Vec<LeaseRecord>, StoreError> {
    ordered(rows, "registry_leases", &["view_id", "ordinal"], lease)
}

fn lease(row: &KitRow) -> Result<LeaseRecord, RowError> {
    Ok(LeaseRecord {
        view_id: integer(row, "view_id")?,
        holder: read_holder(row)?,
        store: store(row)?,
    })
}

fn store(row: &KitRow) -> Result<LeasedStore, RowError> {
    if let Some(identity) = optional_text(row, "graph_identity")? {
        return Ok(LeasedStore::Graph(identity));
    }
    Ok(LeasedStore::Generation {
        key: OwnLayerKey { folder: text(row, "folder")?, index_folder: text(row, "index_folder")? },
        generation: integer(row, "generation")?,
    })
}
