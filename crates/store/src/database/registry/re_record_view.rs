use persistence_kit::{RowStore, StoragePredicate};

use super::id_eq::id_eq;
use super::insert_leases::insert_leases;
use super::layer_matches::layer_matches;
use super::next_id::next_id;
use super::{LeaseHolder, LeasedStore, Registry, StoreState, View, ViewOutcome};
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::text;
use crate::row::RowError;
use crate::StoreError;

impl Registry {
    pub fn re_record_view(&self, holder: &LeaseHolder, view: &View) -> Result<ViewOutcome, StoreError> {
        let number = i64::try_from(view.generation).map_err(|_| {
            StoreError::Row(RowError::OutOfRange { column: "generation", value: i64::MAX })
        })?;
        let mut stores = vec![LeasedStore::Generation { key: view.key.clone(), generation: view.generation }];
        stores.extend(view.graphs.iter().map(|graph| LeasedStore::Graph(graph.identity.clone())));
        self.transaction(|rows| {
            let generations = "registry_own_generations";
            let generation = StoragePredicate::And(vec![
                layer_matches(rows, generations, &view.key)?, id_eq(generations, "generation", number),
            ]);
            if retiring(rows, generations, generation)? {
                return Ok(ViewOutcome::NoCurrentGeneration);
            }
            let graphs = "registry_graphs";
            for graph in &view.graphs {
                if retiring(rows, graphs, text_eq(graphs, "identity", &graph.identity))? {
                    return Ok(ViewOutcome::PinUnavailable { identity: graph.identity.clone() });
                }
            }
            let view_id = next_id(rows, "view")?;
            insert_leases(rows, view_id, holder, &stores)?;
            Ok(ViewOutcome::Taken(View { view_id, ..view.clone() }))
        })
    }
}

fn retiring(rows: &dyn RowStore, table: &str, predicate: StoragePredicate) -> Result<bool, StoreError> {
    let states = query_mapped(rows, table, Some(&predicate), &[], None, |row| StoreState::parse(&text(row, "state")?))?;
    Ok(!states.is_empty() && states.iter().all(|state| *state == StoreState::Retiring))
}
