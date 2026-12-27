use std::collections::BTreeSet;

use persistence_kit::Storage;

use super::holder_matches::holder_matches;
use super::ordered::ordered;
use super::read_holder::read_holder;
use super::{LeaseHolder, ProcessProbe, Registry};
use crate::StoreError;

impl Registry {
    pub fn release_gone(&self, probe: &dyn ProcessProbe) -> Result<Vec<LeaseHolder>, StoreError> {
        let table = "registry_leases";
        let holders: BTreeSet<LeaseHolder> = self.with_storage(|storage, _| {
            ordered(storage.row_store().as_ref(), table, &["pid", "started_at"], read_holder)
        })?.into_iter().collect();
        let gone: Vec<LeaseHolder> = holders.into_iter().filter(|holder| !probe.is_alive(holder)).collect();
        if gone.is_empty() {
            return Ok(gone);
        }
        self.transaction(|rows| {
            for holder in &gone {
                rows.delete(table, &holder_matches(holder)).map_err(StoreError::Kit)?;
            }
            Ok(())
        })?;
        Ok(gone)
    }
}
