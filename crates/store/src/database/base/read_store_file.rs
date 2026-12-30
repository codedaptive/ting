use std::path::Path;

use super::store_file_record::StoreFileRecord;
use super::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::stack::{open_stack_layer, StackLayer, StackOpen};
use crate::layer_file::LayerBelow;
use crate::row::read::{integer, text};

pub(in crate::database) fn read_store_file(path: &Path) -> Result<StoreFileRecord, StoreError> {
    let layer = StackLayer::Plain(path.to_path_buf());
    let store = match open_stack_layer(None, &layer, StackOpen::Reader, false) {
        Err(StoreError::OverlayNeedsBase { .. }) => open_stack_layer(None, &layer, StackOpen::Reader, true)?,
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
