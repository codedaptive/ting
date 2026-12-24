use std::path::Path;
use std::sync::PoisonError;

use super::check_recorded_name::check_recorded_name;
use super::{Store, StoreError};
use crate::database::index_state::LayerOrigin;
use crate::location::{graph_file_path, IdentityName};

impl Store {
    pub fn open_graph_reader(
        state_dir: &Path,
        identity: &str,
        branch: &str,
    ) -> Result<Store, StoreError> {
        let path = graph_file_path(state_dir, identity);
        let mut store = Self::open_reader(&path)?;
        check_recorded_name(store.recorded_identity()?, &path, &IdentityName::Graph(identity.into()))?;
        if let Some(LayerOrigin::Graph { branch: kept, .. }) =
            store.origin.get_mut().unwrap_or_else(PoisonError::into_inner)
        {
            *kept = Some(branch.into());
        }
        Ok(store)
    }
}
