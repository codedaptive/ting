use std::path::Path;
use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::check_recorded_name::check_recorded_name;
use crate::database::base::StoreError;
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
        let record = layer.overlay.recorded_identity()?;
        check_recorded_name(
            record.clone(),
            &path,
            &IdentityName::Graph(identity.into()),
        )?;
        layer.overlay.name_graph_branch(record.as_ref(), branch);
        Ok(layer)
    }
}
