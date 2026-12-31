use std::collections::BTreeMap;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Text};

use super::{LeaseHolder, LeasedStore};
use crate::row::RowError;
use crate::StoreError;

pub(super) fn insert_leases(
    rows: &dyn RowStore, view_id: i64, holder: &LeaseHolder, stores: &[LeasedStore],
) -> Result<(), StoreError> {
    for (ordinal, store) in (0_i64..).zip(stores) {
        let mut values = BTreeMap::from([
            ("view_id".into(), Int(view_id)),
            ("ordinal".into(), Int(ordinal)),
            ("pid".into(), Int(i64::from(holder.pid))),
            ("started_at".into(), Int(holder.started_at)),
        ]);
        match store {
            LeasedStore::Graph(identity) => {
                values.insert("graph_identity".into(), Text(identity.clone()));
            }
            LeasedStore::Generation { key, generation } => {
                let number = i64::try_from(*generation).map_err(|_| {
                    StoreError::Row(RowError::OutOfRange { column: "generation", value: i64::MAX })
                })?;
                values.insert("folder".into(), Text(key.folder.clone()));
                values.insert("index_folder".into(), Text(key.index_folder.clone()));
                values.insert("generation".into(), Int(number));
            }
        }
        rows.insert("registry_leases", values).map_err(StoreError::Kit)?;
    }
    Ok(())
}
