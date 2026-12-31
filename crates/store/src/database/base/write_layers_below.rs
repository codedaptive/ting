use std::collections::BTreeMap;

use persistence_kit::{RowStore, StoragePredicate, TypedValue};

use super::StoreError;
use crate::layer_file::LayerBelow;

pub(in crate::database) fn write_layers_below(
    rows: &dyn RowStore,
    below: &[LayerBelow],
) -> Result<(), StoreError> {
    rows.delete("layers_below", &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
    for layer in below {
        let values = BTreeMap::from([
            ("depth".into(), TypedValue::Int(layer.depth.into())),
            ("identity".into(), TypedValue::Text(layer.identity.clone())),
            ("commit".into(), TypedValue::Text(layer.commit.clone())),
            ("scope_digest".into(), TypedValue::Text(layer.scope_digest.clone())),
        ]);
        rows.insert("layers_below", values).map_err(StoreError::Kit)?;
    }
    Ok(())
}
