use std::path::PathBuf;

use super::layer_matches::layer_matches;
use super::{OwnLayerKey, Registry};
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::text;
use crate::StoreError;

impl Registry {
    pub fn remove_own_layer(&self, key: &OwnLayerKey) -> Result<Vec<PathBuf>, StoreError> {
        self.transaction(|rows| {
            let generations = "registry_own_generations";
            let generation_match = layer_matches(rows, generations, key)?;
            let files = query_mapped(
                rows,
                generations,
                Some(&generation_match),
                &ascending(generations, &["generation"]),
                None,
                |row| Ok(PathBuf::from(text(row, "file")?)),
            )?;
            let pins = "registry_generation_pins";
            let layers = "registry_own_layers";
            for (table, predicate) in [
                (pins, layer_matches(rows, pins, key)?),
                (generations, generation_match),
                (layers, layer_matches(rows, layers, key)?),
            ] {
                rows.delete(table, &predicate).map_err(StoreError::Kit)?;
            }
            Ok(files)
        })
    }
}
