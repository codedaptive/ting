use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use super::current_generation_match::current_generation_match;
use super::graph_holder::graph_holder;
use super::layer_matches::layer_matches;
use super::leased::leased;
use super::leased_store_of::leased_store_of;
use super::{LeasedStore, OwnLayerKey, RegistryStore, RetireOutcome, StoreState};
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::{integer, text};
use crate::StoreError;

pub(super) fn keeper(rows: &dyn RowStore, store: &RegistryStore) -> Result<Option<RetireOutcome>, StoreError> {
    let held = leased_store_of(rows, store)?;
    if let Some(target) = &held {
        if leased(rows, target)? {
            return Ok(Some(RetireOutcome::Leased));
        }
    }
    match store {
        RegistryStore::Graph(id) => graph_keeper(rows, *id, held),
        RegistryStore::Generation { key, generation } => {
            let Ok(number) = i64::try_from(*generation) else { return Ok(None) };
            if is_current(rows, key, number)? {
                return Ok(Some(RetireOutcome::Current));
            }
            let jobs = "registry_jobs";
            let running = rows.count(jobs, Some(&layer_matches(rows, jobs, key)?)).map_err(StoreError::Kit)? > 0;
            Ok(running.then_some(RetireOutcome::NeededByJob))
        }
    }
}

fn graph_keeper(rows: &dyn RowStore, id: i64, held: Option<LeasedStore>) -> Result<Option<RetireOutcome>, StoreError> {
    if graph_holder(rows, id, None)?.is_some() {
        return Ok(Some(RetireOutcome::NeededByJob));
    }
    let Some(LeasedStore::Graph(identity)) = &held else { return Ok(None) };
    let needs = "registry_job_needs";
    if rows.count(needs, Some(&text_eq(needs, "identity", identity))).map_err(StoreError::Kit)? > 0 {
        return Ok(Some(RetireOutcome::NeededByJob));
    }
    if let Some(key) = pinned_by(rows, identity)? {
        return Ok(Some(RetireOutcome::PinnedBy(key)));
    }
    if let Some(child) = child_of(rows, identity)? {
        return Ok(Some(RetireOutcome::ParentOf(child)));
    }
    let newest = "registry_branch_newest";
    let order = ascending(newest, &["repository", "branch"]);
    Ok(query_mapped(rows, newest, Some(&text_eq(newest, "identity", identity)), &order, Some(1), |row| {
        Ok(RetireOutcome::BranchNewest { repository: text(row, "repository")?, branch: text(row, "branch")? })
    })?.pop())
}

fn pinned_by(rows: &dyn RowStore, identity: &str) -> Result<Option<OwnLayerKey>, StoreError> {
    let pins = "registry_generation_pins";
    let order = ascending(pins, &["folder", "index_folder", "generation"]);
    let pinning = query_mapped(rows, pins, Some(&text_eq(pins, "identity", identity)), &order, None, |row| {
        let key = OwnLayerKey { folder: text(row, "folder")?, index_folder: text(row, "index_folder")? };
        Ok((key, integer::<i64, _>(row, "generation")?))
    })?;
    for (key, generation) in pinning {
        if is_current(rows, &key, generation)? {
            return Ok(Some(key));
        }
    }
    Ok(None)
}

fn child_of(rows: &dyn RowStore, identity: &str) -> Result<Option<i64>, StoreError> {
    let graphs = "registry_graphs";
    let retiring = TypedValue::Text(StoreState::Retiring.as_str().into());
    let children = StoragePredicate::And(vec![
        text_eq(graphs, "parent", identity),
        StoragePredicate::Neq(Column::new(graphs, "state"), retiring),
    ]);
    let order = ascending(graphs, &["graph_id"]);
    Ok(query_mapped(rows, graphs, Some(&children), &order, Some(1), |row| integer::<i64, _>(row, "graph_id"))?.pop())
}

fn is_current(rows: &dyn RowStore, key: &OwnLayerKey, number: i64) -> Result<bool, StoreError> {
    Ok(rows.count("registry_own_layers", Some(&current_generation_match(rows, key, number)?)).map_err(StoreError::Kit)? > 0)
}
