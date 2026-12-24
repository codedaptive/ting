use std::collections::BTreeMap;
use std::path::PathBuf;

use persistence_kit::{RowStore, StoragePredicate};
use persistence_kit::TypedValue::{Null, Text};

use super::generation_pins_match::generation_pins_match;
use super::graph_identity::graph_identity;
use super::id_eq::id_eq;
use super::layer_matches::layer_matches;
use super::remove_store_files::remove_store_files;
use super::require_generation::require_generation;
use super::{Registry, RegistryStore, StoreState};
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::location::{preparing_graph_file_path, search_index_file_path};
use crate::row::read::text;
use crate::StoreError;

impl Registry {
    pub fn discard_store(&self, store: &RegistryStore) -> Result<(), StoreError> {
        let (file, search) = self.transaction(|rows| retire(rows, store))?;
        remove_store_files(&file, &search)?;
        if let RegistryStore::Graph(id) = store {
            let preparing = preparing_graph_file_path(&self.state_dir, *id);
            remove_store_files(&preparing, &search_index_file_path(&preparing))?;
        }
        self.transaction(|rows| forget(rows, store))
    }
}

fn retire(rows: &dyn RowStore, store: &RegistryStore) -> Result<(PathBuf, PathBuf), StoreError> {
    let (table, predicate) = match store {
        RegistryStore::Graph(id) => ("registry_graphs", id_eq("registry_graphs", "graph_id", *id)),
        RegistryStore::Generation { key, generation } => {
            let (number, predicate) = require_generation(rows, key, *generation)?;
            let layers = "registry_own_layers";
            let current = StoragePredicate::And(vec![
                layer_matches(layers, key), id_eq(layers, "current_generation", number),
            ]);
            let values = BTreeMap::from([("current_generation".into(), Null)]);
            rows.update(layers, values, &current).map_err(StoreError::Kit)?;
            ("registry_own_generations", predicate)
        }
    };
    let files = query_mapped(rows, table, Some(&predicate), &[], None, |row| {
        Ok((PathBuf::from(text(row, "file")?), PathBuf::from(text(row, "search_index_file")?)))
    })?.pop().ok_or_else(|| StoreError::NotInRegistry { what: match store {
        RegistryStore::Graph(id) => format!("graph {id}"),
        RegistryStore::Generation { key, generation } => {
            format!("generation {}/{}#{generation}", key.folder, key.index_folder)
        }
    } })?;
    let values = BTreeMap::from([("state".into(), Text(StoreState::Retiring.as_str().into()))]);
    rows.update(table, values, &predicate).map_err(StoreError::Kit)?;
    Ok(files)
}

fn forget(rows: &dyn RowStore, store: &RegistryStore) -> Result<(), StoreError> {
    let delete = |table, predicate| rows.delete(table, &predicate).map_err(StoreError::Kit);
    match store {
        RegistryStore::Graph(id) => {
            if let Some(identity) = graph_identity(rows, *id)? {
                let newest = "registry_branch_newest";
                delete(newest, text_eq(newest, "identity", &identity))?;
            }
            for table in ["registry_graph_branches", "registry_graphs"] {
                delete(table, id_eq(table, "graph_id", *id))?;
            }
        }
        RegistryStore::Generation { key, generation } => {
            let (number, predicate) = require_generation(rows, key, *generation)?;
            delete("registry_generation_pins", generation_pins_match(key, number))?;
            delete("registry_own_generations", predicate)?;
        }
    }
    Ok(())
}
