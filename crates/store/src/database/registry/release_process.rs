use super::holder_matches::holder_matches;
use super::{LeaseHolder, Registry};
use crate::StoreError;

impl Registry {
    pub fn release_process(&self, holder: &LeaseHolder) -> Result<usize, StoreError> {
        self.transaction(|rows| rows.delete("registry_leases", &holder_matches(holder)).map_err(StoreError::Kit))
    }
}
