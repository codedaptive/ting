use std::sync::PoisonError;

use super::Store;
use crate::database::index_state::LayerOrigin;

impl Store {
    pub(in crate::database) fn name_graph_branch(&mut self, branch: &str) {
        if let Some(LayerOrigin::Graph { branch: kept, .. }) =
            self.origin.get_mut().unwrap_or_else(PoisonError::into_inner)
        {
            *kept = Some(branch.into());
        }
    }
}
