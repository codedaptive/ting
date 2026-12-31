use std::collections::BTreeMap;
use std::path::Path;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Text};

use super::{OwnLayerKey, StoreState};
use crate::location::{own_generation_file_path, search_index_file_path};
use crate::StoreError;

pub(super) fn insert_generation(
    rows: &dyn RowStore, key: &OwnLayerKey, number: i64, generation: u64,
    pins: &[String], state: StoreState,
) -> Result<(), StoreError> {
    let dir = Path::new(&key.folder).join(&key.index_folder);
    let file = own_generation_file_path(&dir, generation);
    let own = BTreeMap::from([
        ("folder".into(), Text(key.folder.clone())),
        ("index_folder".into(), Text(key.index_folder.clone())),
        ("generation".into(), Int(number)),
    ]);
    let mut values = own.clone();
    values.insert("file".into(), Text(file.display().to_string()));
    values.insert("search_index_file".into(), Text(search_index_file_path(&file).display().to_string()));
    values.insert("state".into(), Text(state.as_str().into()));
    rows.insert("registry_own_generations", values).map_err(StoreError::Kit)?;
    for (depth, pin) in (1_i64..).zip(pins) {
        let mut values = own.clone();
        values.insert("depth".into(), Int(depth));
        values.insert("identity".into(), Text(pin.clone()));
        rows.insert("registry_generation_pins", values).map_err(StoreError::Kit)?;
    }
    Ok(())
}
