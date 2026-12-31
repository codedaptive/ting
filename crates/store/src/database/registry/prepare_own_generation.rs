use std::collections::BTreeMap;
use super::insert_generation::insert_generation;

use persistence_kit::TypedValue::{Int, Text};

use super::layer_matches::layer_matches;
use super::{OwnLayerKey, Registry, StoreState};
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::{integer, text};
use crate::row::RowError;
use crate::StoreError;

impl Registry {
    pub fn prepare_own_generation(&self, key: &OwnLayerKey, pins: &[String]) -> Result<u64, StoreError> {
        self.transaction(|rows| {
            let table = "registry_own_layers";
            let (folder, number) = query_mapped(
                rows, table, Some(&layer_matches(rows, table, key)?), &[], None,
                |row| Ok((text(row, "folder")?, integer::<i64, _>(row, "next_generation")?)),
            )?.pop().unwrap_or_else(|| (key.folder.clone(), 1));
            let key = OwnLayerKey { folder, index_folder: key.index_folder.clone() };
            let range = || StoreError::Row(RowError::OutOfRange {
                column: "next_generation", value: number,
            });
            let generation = u64::try_from(number).map_err(|_| range())?;
            let mut layer = BTreeMap::from([
                ("folder".into(), Text(key.folder.clone())),
                ("index_folder".into(), Text(key.index_folder.clone())),
            ]);
            layer.insert("next_generation".into(), Int(number.checked_add(1).ok_or_else(range)?));
            rows.upsert(table, layer, &["folder".into(), "index_folder".into()]).map_err(StoreError::Kit)?;

            insert_generation(rows, &key, number, generation, pins, StoreState::Preparing)?;
            Ok(generation)
        })
    }
}
