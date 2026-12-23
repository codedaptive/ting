use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use ::store::OverlayBase;
use ::store::StateRead;
use ::store::Store;
use ::store::StoreError;

use super::indexed_project::IndexedProject;
use super::layer_view::LayerView;
use super::view_totals::view_totals;

impl IndexedProject {
    pub(crate) fn layer_view(&self) -> Result<LayerView, String> {
        let Some(base) = self.base.as_deref() else {
            return Ok(LayerView::default());
        };
        let merged = self.graph.store();
        let key = [
            merged.revision().map_err(|e| e.to_string())?,
            base.revision().map_err(|e| e.to_string())?,
        ];
        let mut slot = self
            .layer_ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((cached, view)) = slot.as_ref() {
            if *cached == key {
                return Ok(view.clone());
            }
        }
        let read = merged
            .read_one_state(|view| Ok((read_layer_ids(view, base)?, view_totals(view)?)))
            .map_err(|e| e.to_string())?;
        let StateRead::Read { value: (ids, totals), .. } = read else {
            return Err("search: the layers kept changing while the view was read".to_string());
        };
        let view = LayerView { ids: Arc::new(ids), totals };
        *slot = Some((key, view.clone()));
        Ok(view)
    }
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
