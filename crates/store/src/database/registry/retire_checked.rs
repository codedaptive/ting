use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::path::PathBuf;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Null, Text};

use super::current_generation_match::current_generation_match;
use super::generation_pins_match::generation_pins_match;
use super::graph_identity::graph_identity;
use super::id_eq::id_eq;
use super::leased::leased;
use super::leased_store_of::leased_store_of;
use super::remove_preparing_files::remove_preparing_files;
use super::remove_store_files::remove_store_files;
use super::require_generation::require_generation;
use super::{OwnLayerKey, Registry, RegistryStore, RetireOutcome, StoreState};
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::text;
use crate::StoreError;

impl Registry {
    pub(super) fn retire_checked(
        &self,
        store: &RegistryStore,
        check: impl FnOnce(&dyn RowStore) -> Result<Option<RetireOutcome>, StoreError>,
    ) -> Result<RetireOutcome, StoreError> {
        let (file, search, search_files) = match self.transaction(|rows| retire(rows, store, check))? {
            ControlFlow::Break(kept) => return Ok(kept),
            ControlFlow::Continue(files) => files,
        };
        remove_store_files(&file, &search)?;
        for path in search_files {
            remove_store_files(&path, &path)?;
        }
        if let RegistryStore::Graph(id) = store {
            remove_preparing_files(&self.state_dir, *id)?;
        }
        self.transaction(|rows| forget(rows, store))?;
        Ok(RetireOutcome::Retired)
    }
}

fn retire(
    rows: &dyn RowStore,
    store: &RegistryStore,
    check: impl FnOnce(&dyn RowStore) -> Result<Option<RetireOutcome>, StoreError>,
) -> Result<ControlFlow<RetireOutcome, (PathBuf, PathBuf, Vec<PathBuf>)>, StoreError> {
    let (table, predicate, current) = match store {
        RegistryStore::Graph(id) => ("registry_graphs", id_eq("registry_graphs", "graph_id", *id), None),
        RegistryStore::Generation { key, generation } => {
            let (number, predicate) = require_generation(rows, key, *generation)?;
            ("registry_own_generations", predicate, Some(current_generation_match(rows, key, number)?))
        }
    };
    let files = query_mapped(rows, table, Some(&predicate), &[], None, |row| {
        Ok((PathBuf::from(text(row, "file")?), PathBuf::from(text(row, "search_index_file")?)))
    })?.pop().ok_or_else(|| missing(store))?;
    if let Some(kept) = check(rows)? {
        return Ok(ControlFlow::Break(kept));
    }
    if let Some(current) = current {
        let values = BTreeMap::from([("current_generation".into(), Null)]);
        rows.update("registry_own_layers", values, &current).map_err(StoreError::Kit)?;
    }
    let values = BTreeMap::from([("state".into(), Text(StoreState::Retiring.as_str().into()))]);
    rows.update(table, values, &predicate).map_err(StoreError::Kit)?;
    let paths = if let RegistryStore::Graph(id) = store {
            let searches = "registry_graph_search_files";
            let graph = id_eq(searches, "graph_id", *id);
            let paths = query_mapped(rows, searches, Some(&graph), &[], None, |row| {
                Ok(PathBuf::from(text(row, "file")?))
            })?;
            paths
    } else { Vec::new() };
    Ok(ControlFlow::Continue((files.0, files.1, paths)))
}

fn missing(store: &RegistryStore) -> StoreError {
    StoreError::NotInRegistry { what: match store {
        RegistryStore::Graph(id) => format!("graph {id}"),
        RegistryStore::Generation { key, generation } => {
            format!("generation {}/{}#{generation}", key.folder, key.index_folder)
        }
    } }
}

fn forget(rows: &dyn RowStore, store: &RegistryStore) -> Result<(), StoreError> {
    if let Some(held) = leased_store_of(rows, store)? {
        if leased(rows, &held)? {
            return Ok(());
        }
    }
    match store {
        RegistryStore::Graph(id) => forget_graph(rows, *id),
        RegistryStore::Generation { key, generation } => forget_generation(rows, key, *generation),
    }
}

fn forget_graph(rows: &dyn RowStore, id: i64) -> Result<(), StoreError> {
    if let Some(identity) = graph_identity(rows, id)? {
        let newest = "registry_branch_newest";
        rows.delete(newest, &text_eq(newest, "identity", &identity)).map_err(StoreError::Kit)?;
    }
    for table in ["registry_graph_branches", "registry_graph_search_files", "registry_graphs"] {
        rows.delete(table, &id_eq(table, "graph_id", id)).map_err(StoreError::Kit)?;
    }
    Ok(())
}

fn forget_generation(rows: &dyn RowStore, key: &OwnLayerKey, generation: u64) -> Result<(), StoreError> {
    let (number, predicate) = require_generation(rows, key, generation)?;
    rows.delete("registry_generation_pins", &generation_pins_match(rows, key, number)?).map_err(StoreError::Kit)?;
    rows.delete("registry_own_generations", &predicate).map_err(StoreError::Kit)?;
    Ok(())
}
