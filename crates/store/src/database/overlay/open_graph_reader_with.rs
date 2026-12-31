use std::path::Path;

use super::layered_store::LayeredStore;
use crate::database::base::check_recorded_name::check_recorded_name;
use crate::database::base::StoreError;
use crate::location::{graph_file_path, IdentityName};

pub(super) fn open_graph_reader_with(
    state_dir: &Path,
    identity: &str,
    branch: &str,
    open: impl FnOnce(&Path) -> Result<LayeredStore, StoreError>,
) -> Result<LayeredStore, StoreError> {
    let path = graph_file_path(state_dir, identity);
    let mut layer = open(&path)?;
    let record = layer.overlay.recorded_identity()?;
    check_recorded_name(record.clone(), &path, &IdentityName::Graph(identity.into()))?;
    layer.overlay.name_graph_branch(record.as_ref(), branch);
    Ok(layer)
}
