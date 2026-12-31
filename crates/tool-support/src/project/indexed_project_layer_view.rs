use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use ::graph::graph::store_reader::StoreGraph;
use ::store::OverlayBase;
use ::store::StateRead;
use ::store::Store;
use ::store::StoreError;

use super::indexed_project::IndexedProject;
use super::layer_view::LayerView;
use super::store_bracket_mark::StoreBracketMark;
use ::search::search::rank::view_corpus_stats;
use ::search::search::rank::ViewTotals;

impl IndexedProject {
    pub(crate) fn layer_view_in(&self, view: &Store) -> Result<LayerView, String> {
        let base = self.base.as_deref();
        let revision = view.revision().map_err(|e| e.to_string())?;
        let base_revision = match base {
            Some(base) => base.revision().map_err(|e| e.to_string())?,
            None => revision,
        };
        let key = [revision, base_revision];
        let mut slot = self
            .layer_ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((cached, held)) = slot.as_ref() {
            if *cached == key {
                return Ok(held.clone());
            }
        }
        let (ids, on_error) = match base {
            Some(base) => (
                read_layer_ids(view, base).map_err(|e| e.to_string())?,
                ViewTotals::Unread,
            ),
            None => (Vec::new(), ViewTotals::Store),
        };
        let ids = Arc::new(ids);
        let Ok(totals) = read_totals(view) else {
            return Ok(LayerView { ids, totals: on_error });
        };
        let fresh = LayerView { ids, totals };
        *slot = Some((key, fresh.clone()));
        Ok(fresh)
    }
}

pub(super) fn search_in_one_state<T>(
    graph: &StoreGraph,
    mut read: impl FnMut(&Store) -> Result<T, String>,
) -> Result<T, String> {
    if StoreBracketMark::is_open(graph) {
        return read(graph.store());
    }
    #[cfg(test)]
    OWN_SEARCH_BRACKETS.set(OWN_SEARCH_BRACKETS.get() + 1);
    match graph.store().read_one_state(|view| Ok(read(view))).map_err(|e| e.to_string())? {
        StateRead::Read { value, .. } => value,
        StateRead::Unsettled { .. } => {
            Err("search: the layers kept changing while the view was read".to_string())
        }
    }
}

#[cfg(test)]
thread_local! {
    static OWN_SEARCH_BRACKETS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(super) fn own_search_brackets() -> usize {
    OWN_SEARCH_BRACKETS.get()
}

fn read_totals(view: &Store) -> Result<ViewTotals, String> {
    Ok(view_corpus_stats(view)?.map_or(ViewTotals::Unread, ViewTotals::Read))
}

fn read_layer_ids(merged: &Store, base: &dyn OverlayBase) -> Result<Vec<String>, StoreError> {
    let base_hashes: HashMap<String, String> = base.file_hashes()?.into_iter().collect();
    let mut ids = Vec::new();
    for (path, hash) in merged.file_hashes()? {
        if base_hashes.get(&path) == Some(&hash) {
            continue;
        }
        ids.extend(merged.nodes_by_file(&path)?.into_iter().map(|node| node.id));
    }
    Ok(ids)
}
