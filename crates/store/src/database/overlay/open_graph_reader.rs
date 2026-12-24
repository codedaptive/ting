use std::path::Path;
use std::sync::{Arc, PoisonError};

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::check_recorded_name::check_recorded_name;
use crate::database::base::StoreError;
use crate::database::index_state::LayerOrigin;
use crate::location::{graph_file_path, IdentityName};

impl LayeredStore {
    pub fn open_graph_reader(
        state_dir: &Path,
        identity: &str,
        branch: &str,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        let path = graph_file_path(state_dir, identity);
        let mut layer = Self::open_reader(&path, base)?;
        check_recorded_name(
            layer.overlay.recorded_identity()?,
            &path,
            &IdentityName::Graph(identity.into()),
        )?;
        if let Some(LayerOrigin::Graph { branch: kept, .. }) =
            layer.overlay.origin.get_mut().unwrap_or_else(PoisonError::into_inner)
        {
            *kept = Some(branch.into());
        }
        Ok(layer)
    }
}
