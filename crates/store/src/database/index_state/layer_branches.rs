use std::sync::PoisonError;

use super::LayerOrigin;
use crate::database::base::store::Store;
use crate::database::overlay::layer_branches::LayerBranches;

impl LayerBranches for Store {
    fn set_layer_branches(&self, branches: &[String]) {
        if let Some(layer) = self.layer.as_deref() {
            return layer.set_layer_branches(branches);
        }
        let Some(name) = branches.last() else {
            return;
        };
        let mut origin = self.origin.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(LayerOrigin::Graph { branch, .. }) = origin.as_mut() {
            branch.clone_from(name);
        }
    }
}
