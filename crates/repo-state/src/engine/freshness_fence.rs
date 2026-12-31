use std::path::PathBuf;
use std::sync::PoisonError;

use super::measurement_registry::MeasurementRegistry;

#[must_use = "dropping the fence lets the database be measured again"]
pub struct FreshnessFence {
    pub(super) registry: &'static MeasurementRegistry,
    pub(super) database: PathBuf,
}

impl Drop for FreshnessFence {
    fn drop(&mut self) {
        let mut state = self
            .registry
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(index) = state
            .fenced
            .iter()
            .position(|database| *database == self.database)
        {
            state.fenced.swap_remove(index);
        }
    }
}
