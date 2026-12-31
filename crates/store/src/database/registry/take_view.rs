use std::path::PathBuf;

use persistence_kit::{RowStore, StoragePredicate};

use super::generation_pins_match::generation_pins_match;
use super::id_eq::id_eq;
use super::insert_leases::insert_leases;
use super::layer_matches::layer_matches;
use super::next_id::next_id;
use super::optional_number::optional_number;
use super::{LeaseHolder, LeasedStore, OwnLayerKey, Registry, StoreState, View, ViewGraph, ViewOutcome};
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::text;
use crate::row::{KitRow, RowError};
use crate::StoreError;

impl Registry {
    pub fn take_view(&self, key: &OwnLayerKey, holder: &LeaseHolder) -> Result<ViewOutcome, StoreError> {
        self.transaction(|rows| {
            let layers = "registry_own_layers";
            let current = query_mapped(rows, layers, Some(&layer_matches(rows, layers, key)?), &[], None,
                |row| optional_number::<i64>(row, "current_generation"))?.pop().flatten();
            let Some(number) = current else {
                return Ok(ViewOutcome::NoCurrentGeneration);
            };
            let generation = u64::try_from(number).map_err(|_| {
                StoreError::Row(RowError::OutOfRange { column: "current_generation", value: number })
            })?;
            let generations = "registry_own_generations";
            let predicate = StoragePredicate::And(vec![
                layer_matches(rows, generations, key)?, id_eq(generations, "generation", number),
            ]);
            let Some((file, search_index_file)) = published(rows, generations, predicate)? else {
                return Ok(ViewOutcome::NoCurrentGeneration);
            };
            let pins = "registry_generation_pins";
            let identities = query_mapped(rows, pins, Some(&generation_pins_match(rows, key, number)?),
                &ascending(pins, &["depth"]), None, |row| text(row, "identity"))?;
            let graphs_table = "registry_graphs";
            let mut graphs = Vec::with_capacity(identities.len());
            for identity in identities {
                let by_identity = text_eq(graphs_table, "identity", &identity);
                let Some((file, search_index_file)) = published(rows, graphs_table, by_identity)? else {
                    return Ok(ViewOutcome::PinUnavailable { identity });
                };
                graphs.push(ViewGraph { identity, file, search_index_file });
            }
            let mut stores = vec![LeasedStore::Generation { key: key.clone(), generation }];
            stores.extend(graphs.iter().map(|graph| LeasedStore::Graph(graph.identity.clone())));
            let view_id = next_id(rows, "view")?;
            insert_leases(rows, view_id, holder, &stores)?;
            Ok(ViewOutcome::Taken(View {
                view_id, key: key.clone(), generation, file, search_index_file, graphs,
            }))
        })
    }
}

fn published(
    rows: &dyn RowStore, table: &str, predicate: StoragePredicate,
) -> Result<Option<(PathBuf, PathBuf)>, StoreError> {
    let published = StoragePredicate::And(vec![
        predicate, text_eq(table, "state", StoreState::Published.as_str()),
    ]);
    Ok(query_mapped(rows, table, Some(&published), &[], Some(1), files)?.pop())
}

fn files(row: &KitRow) -> Result<(PathBuf, PathBuf), RowError> {
    Ok((text(row, "file")?.into(), text(row, "search_index_file")?.into()))
}
