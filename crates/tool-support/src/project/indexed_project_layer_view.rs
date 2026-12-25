use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use ::store::OverlayBase;
use ::store::StateRead;
use ::store::Store;
use ::store::StoreError;

use super::indexed_project::IndexedProject;
use super::layer_view::LayerView;
use ::search::search::rank::view_corpus_stats;
use ::search::search::rank::ViewTotals;

impl IndexedProject {
    pub(crate) fn layer_view(&self) -> Result<LayerView, String> {
        let base = self.base.as_deref();
        let merged = self.graph.store();
        let revision = merged.revision().map_err(|e| e.to_string())?;
        let base_revision = match base {
            Some(base) => base.revision().map_err(|e| e.to_string())?,
            None => revision,
        };
        let key = [revision, base_revision];
        let mut slot = self
            .layer_ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((cached, view)) = slot.as_ref() {
            if *cached == key {
                return Ok(view.clone());
            }
        }
        let ((ids, totals), on_error) = match base {
            Some(base) => (settled_layers(merged, base)?, ViewTotals::Unread),
            None => ((Vec::new(), read_totals(merged)), ViewTotals::Store),
        };
        let ids = Arc::new(ids);
        let Ok(totals) = totals else {
            return Ok(LayerView { ids, totals: on_error });
        };
        let view = LayerView { ids, totals };
        *slot = Some((key, view.clone()));
        Ok(view)
    }
}

type LayersRead = (Vec<String>, Result<ViewTotals, String>);

fn settled_layers(merged: &Store, base: &dyn OverlayBase) -> Result<LayersRead, String> {
    let read = merged
        .read_one_state(|view| Ok((read_layer_ids(view, base)?, read_totals(view))))
        .map_err(|e| e.to_string())?;
    let StateRead::Read { value, .. } = read else {
        return Err("search: the layers kept changing while the view was read".to_string());
    };
    Ok(value)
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
