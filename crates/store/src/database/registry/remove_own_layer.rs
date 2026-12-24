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
            let files = query_mapped(
                rows,
                generations,
                Some(&layer_matches(generations, key)),
                &ascending(generations, &["generation"]),
                None,
                |row| Ok(PathBuf::from(text(row, "file")?)),
            )?;
            for table in ["registry_generation_pins", generations, "registry_own_layers"] {
                rows.delete(table, &layer_matches(table, key))
                    .map_err(StoreError::Kit)?;
            }
            Ok(files)
        })
    }
}
