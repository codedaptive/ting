use std::sync::PoisonError;

use super::Store;
use crate::database::index_state::LayerOrigin;
use crate::identity::RecordedIdentity;

impl Store {
    pub(in crate::database) fn name_graph_branch(
        &mut self,
        record: Option<&RecordedIdentity>,
        branch: &str,
    ) {
        if let Some(RecordedIdentity::Graph { identity, .. }) = record {
            *self.origin.get_mut().unwrap_or_else(PoisonError::into_inner) =
                Some(LayerOrigin::Graph {
                    branch: Some(branch.into()),
                    identity: identity.clone(),
                });
        }
    }
}
