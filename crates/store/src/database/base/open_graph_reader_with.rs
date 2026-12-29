use std::path::Path;

use super::check_recorded_name::check_recorded_name;
use super::{Store, StoreError};
use crate::location::{graph_file_path, IdentityName};

impl Store {
    pub(super) fn open_graph_reader_with(
        state_dir: &Path,
        identity: &str,
        branch: &str,
        open: fn(&Path) -> Result<Store, StoreError>,
    ) -> Result<Store, StoreError> {
        let path = graph_file_path(state_dir, identity);
        let mut store = open(&path)?;
        let record = store.recorded_identity()?;
        check_recorded_name(record.clone(), &path, &IdentityName::Graph(identity.into()))?;
        store.name_graph_branch(record.as_ref(), branch);
        Ok(store)
    }
}
