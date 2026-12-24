use std::path::Path;

use super::store_file_record::StoreFileRecord;
use super::{Store, StoreError};
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::layer_file::LayerBelow;
use crate::row::read::{integer, text};

pub(in crate::database) fn read_store_file(path: &Path) -> Result<StoreFileRecord, StoreError> {
    let store = match Store::open_layer_reader(path, false) {
        Err(StoreError::OverlayNeedsBase { .. }) => Store::open_layer_reader(path, true)?,
        result => result?,
    };
    let order = ascending("layers_below", &["depth"]);
    let layers_below = query_mapped(store.rows().as_ref(), "layers_below", None, &order, None, |row| {
        Ok(LayerBelow {
            depth: integer(row, "depth")?,
            identity: text(row, "identity")?,
            commit: text(row, "commit")?,
            scope_digest: text(row, "scope_digest")?,
        })
    })?;
    Ok(StoreFileRecord {
        recorded: store.recorded_identity()?,
        layers_below,
        completion: store.own_completion()?,
    })
}
