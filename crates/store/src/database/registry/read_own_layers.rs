use persistence_kit::RowStore;

use super::grouped::grouped;
use super::optional_number::optional_number;
use super::ordered::ordered;
use super::{GenerationRecord, OwnLayerKey, OwnLayerRecord, StoreState};
use crate::row::read::{integer, text};
use crate::row::{KitRow, RowError};
use crate::StoreError;

pub(super) fn read_own_layers(rows: &dyn RowStore) -> Result<Vec<OwnLayerRecord>, StoreError> {
    let mut pins = grouped(ordered(rows, "registry_generation_pins",
        &["folder", "index_folder", "generation", "depth"], |row| {
            Ok(((key(row)?, integer::<u64, _>(row, "generation")?), text(row, "identity")?))
        })?);
    let mut records = ordered(rows, "registry_own_generations",
        &["folder", "index_folder", "generation"], |row| {
            Ok((key(row)?, GenerationRecord {
                generation: integer(row, "generation")?,
                file: text(row, "file")?.into(),
                search_index_file: text(row, "search_index_file")?.into(),
                state: StoreState::parse(&text(row, "state")?)?,
                pins: Vec::new(),
            }))
        })?;
    for (key, record) in &mut records {
        record.pins = pins.remove(&(key.clone(), record.generation)).unwrap_or_default();
    }
    let mut generations = grouped(records);
    let mut layers = ordered(rows, "registry_own_layers", &["folder", "index_folder"], |row| {
        let (folder, index_folder) = key(row)?;
        Ok(OwnLayerRecord {
            key: OwnLayerKey { folder, index_folder },
            current_generation: optional_number(row, "current_generation")?,
            generations: Vec::new(),
            last_used_at: optional_number(row, "last_used_at")?,
            unreferenced_since: optional_number(row, "unreferenced_since")?,
        })
    })?;
    for layer in &mut layers {
        let key = (layer.key.folder.clone(), layer.key.index_folder.clone());
        layer.generations = generations.remove(&key).unwrap_or_default();
    }
    Ok(layers)
}

fn key(row: &KitRow) -> Result<(String, String), RowError> {
    Ok((text(row, "folder")?, text(row, "index_folder")?))
}
