//! `rebind_step`: after a sync's first resolution pass, reopen what its changes may bind differently.

use std::collections::{HashMap, HashSet};

use super::distinct_files::distinct_files;
use super::plan_rebind::plan_rebind;
use super::rebind_reopen::rebind_reopen;
use super::rebind_wanted::rebind_wanted;
use super::resurrect_stale_resolution_edges::resurrect_stale_resolution_edges;
use super::sync_run::SyncRun;
use ::shared::{Edge, Language};
use ::store::layer_file::OverrideCause;
use ::store::{HideCauses, Store, StoreError};
use crate::{IndexResult, ResolutionOutcome};

pub(crate) const RETRY_PER_NAME_CEILING: usize = 500;
pub(crate) const RETRY_PER_MODULE_CEILING: usize = 5000;

pub(super) fn rebind_step(
    run: &SyncRun,
    delta: &[String],
    changed: &HashSet<String>,
    result: &IndexResult,
    pending: &mut bool,
) -> Result<(), StoreError> {
    if rebind_wanted(result.cancelled, delta, &result.resolution) {
        rebind_names(run, delta, changed, pending)?;
    }
    if !result.cancelled && matches!(result.resolution, ResolutionOutcome::Ran(_)) {
        rebind_typed_reads(run, changed, pending)?;
    }
    Ok(())
}

fn rebind_names(
    run: &SyncRun,
    delta: &[String],
    changed: &HashSet<String>,
    pending: &mut bool,
) -> Result<(), StoreError> {
    let counted_up_to = if changed.is_empty() { None } else { Some(run.store.max_edge_id()?) };
    let names: Vec<&str> = delta.iter().map(String::as_str).collect();
    rebind_reopen(
        || resurrect_stale_resolution_edges(run.store, delta, changed, counted_up_to),
        run,
        pending,
        || {
            run.store
                .requeue_retryable_parked_references(&names, RETRY_PER_NAME_CEILING, RETRY_PER_MODULE_CEILING)
                .map(|_| ())
        },
    )
}

fn rebind_typed_reads(run: &SyncRun, changed: &HashSet<String>, pending: &mut bool) -> Result<(), StoreError> {
    if !any_python(run.store, changed)? {
        return Ok(());
    }
    let mut edges = run.store.resolution_edges_by_source_language(Language::Python)?;
    edges.retain(|found| type_read_from(&found.edge, changed));
    let targets: Vec<&str> = edges.iter().map(|found| found.edge.target.as_str()).collect();
    let names: HashMap<String, String> =
        run.store.nodes_by_ids(&targets)?.into_iter().map(|node| (node.id, node.name)).collect();
    let causes: HideCauses<i64> = edges
        .iter()
        .filter_map(|found| {
            let name = names.get(&found.edge.target)?.clone();
            Some((found.edge_id, [OverrideCause::Name(name)].into()))
        })
        .collect();
    let (ids, references) = plan_rebind(edges, changed);
    if references.is_empty() {
        return Ok(());
    }
    rebind_reopen(
        || {
            run.store.replace_edges_with_references(&ids, &references, &causes)?;
            Ok(distinct_files(references.iter().map(|reference| reference.file_path.clone())))
        },
        run,
        pending,
        || Ok(()),
    )
}

fn any_python(store: &Store, paths: &HashSet<String>) -> Result<bool, StoreError> {
    for path in paths {
        if store.nodes_by_file(path)?.iter().any(|node| node.language == Language::Python) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn type_read_from(edge: &Edge, paths: &HashSet<String>) -> bool {
    edge.metadata
        .as_ref()
        .and_then(|metadata| metadata.get("typeFrom")?.as_array())
        .is_some_and(|read| read.iter().filter_map(|path| path.as_str()).any(|path| paths.contains(path)))
}
