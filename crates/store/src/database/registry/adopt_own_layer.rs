use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use persistence_kit::{RowStore, Storage};
use persistence_kit::TypedValue::{Int, Null, Text};

use super::current_after_rebuild::current_after_rebuild;
use super::rebuild_candidate::RebuildCandidate;
use super::finished::finished;
use super::insert_generation::insert_generation;
use super::matches_generation::matches_generation;
use super::layer_matches::layer_matches;
use super::leased::leased;
use super::remove_store_files::remove_store_files;
use super::{LeasedStore, OwnLayerKey, Registry, StoreState};
use crate::database::base::file_error::file_error;
use crate::database::base::read_store_file::read_store_file;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::location::{graph_file_path, own_generation_file_path, own_generation_numbers, search_index_file_path};
use crate::row::read::{integer, text};
use crate::row::RowError;
use crate::StoreError;

impl Registry {
    pub fn adopt_own_layer(&self, key: &OwnLayerKey, now: i64) -> Result<Option<u64>, StoreError> {
        let dir = Path::new(&key.folder).join(&key.index_folder);
        let numbers = own_generation_numbers(&dir).map_err(|error| file_error(&dir, error))?;
        let Some(&highest) = numbers.last() else { return Ok(None) };
        let next = registry_number(highest)?.checked_add(1).ok_or_else(out_of_range)?;
        let mut candidates = Vec::new();
        let mut finished = BTreeMap::new();
        for generation in numbers {
            let file = own_generation_file_path(&dir, generation);
            let Ok(pins) = finished_pins(&file, key, generation) else { continue };
            let mut pins_adopted = true;
            if let Some(pins) = pins {
                for pin in &pins {
                    pins_adopted &= adopt_pin(self, pin, now)?;
                }
                finished.insert(generation, pins);
            }
            candidates.push(RebuildCandidate {
                generation, finished: finished.contains_key(&generation), pins_adopted,
            });
        }
        let choice = current_after_rebuild(&candidates);
        let discard = self.transaction(|rows| {
            let layers = "registry_own_layers";
            let (folder, recorded) = query_mapped(
                rows, layers, Some(&layer_matches(rows, layers, key)?), &[], None,
                |row| Ok((text(row, "folder")?, integer::<i64, _>(row, "next_generation")?)),
            )?.pop().unwrap_or_else(|| (key.folder.clone(), 1));
            let key = OwnLayerKey { folder, index_folder: key.index_folder.clone() };
            let current = choice.current.map(registry_number).transpose()?.map_or(Null, Int);
            let values = BTreeMap::from([
                ("folder".into(), Text(key.folder.clone())),
                ("index_folder".into(), Text(key.index_folder.clone())),
                ("next_generation".into(), Int(recorded.max(next))),
                ("last_used_at".into(), Int(now)),
                ("current_generation".into(), current),
            ]);
            rows.upsert(layers, values, &["folder".into(), "index_folder".into()]).map_err(StoreError::Kit)?;
            let table = "registry_own_generations";
            let existing: HashSet<_> = query_mapped(rows, table, Some(&layer_matches(rows, table, &key)?),
                &[], None, |row| integer::<u64, _>(row, "generation"))?.into_iter().collect();
            for (generation, pins) in finished {
                if !existing.contains(&generation) {
                    insert_generation(rows, &key, registry_number(generation)?, generation, &pins, StoreState::Published)?;
                }
            }
            unleased(rows, &key, &choice.discard)
        })?;
        for generation in discard {
            let file = own_generation_file_path(&dir, generation);
            remove_store_files(&file, &search_index_file_path(&file))?;
        }
        Ok(choice.current)
    }
}

fn finished_pins(file: &Path, key: &OwnLayerKey, number: u64) -> Result<Option<Vec<String>>, StoreError> {
    let record = read_store_file(file)?;
    if !finished(&record, |identity| matches_generation(identity, key, number)) {
        return Ok(None);
    }
    Ok(Some(record.layers_below.into_iter().map(|layer| layer.identity).collect()))
}

fn unleased(rows: &dyn RowStore, key: &OwnLayerKey, generations: &[u64]) -> Result<Vec<u64>, StoreError> {
    let mut unleased = Vec::new();
    for &generation in generations {
        if !leased(rows, &LeasedStore::Generation { key: key.clone(), generation })? {
            unleased.push(generation);
        }
    }
    Ok(unleased)
}

fn adopt_pin(registry: &Registry, pin: &str, now: i64) -> Result<bool, StoreError> {
    let states = registry.with_storage(|storage, _| {
        let table = "registry_graphs";
        query_mapped(storage.row_store().as_ref(), table, Some(&text_eq(table, "identity", pin)), &[], None,
            |row| StoreState::parse(&text(row, "state")?))
    })?;
    if !states.is_empty() {
        return Ok(states.contains(&StoreState::Published));
    }
    let file = graph_file_path(&registry.state_dir, pin);
    match registry.adopt_graph(&file, now) {
        Ok(_) => Ok(true),
        Err(StoreError::NoIndex { .. } | StoreError::IncompatibleStore { .. }) => Ok(false),
        Err(error) => Err(error),
    }
}

fn registry_number(number: u64) -> Result<i64, StoreError> {
    i64::try_from(number).map_err(|_| out_of_range())
}

fn out_of_range() -> StoreError {
    StoreError::Row(RowError::OutOfRange { column: "next_generation", value: i64::MAX })
}
