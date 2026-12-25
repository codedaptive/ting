use std::path::Path;
use std::sync::PoisonError;

use super::freshness_fence::FreshnessFence;
use super::measurement_pending::MeasurementPending;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_root::measurement_root;

impl MeasurementRegistry {
    pub(super) fn fence(&'static self, database: &Path) -> FreshnessFence {
        let database = measurement_root(database).unwrap_or_else(|_| database.to_path_buf());
        let fenced = |pending: &MeasurementPending| {
            measurement_root(&pending.database).is_ok_and(|other| other == database)
        };
        let _ending = self.ending.lock().unwrap_or_else(PoisonError::into_inner);
        let handles = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.fenced.push(database.clone());
            state.pending.retain(|(_, pending)| !fenced(pending));
            state
                .live
                .iter_mut()
                .filter(|(pending, _)| fenced(pending))
                .filter_map(|(pending, handle)| {
                    pending.settle(Ok(None));
                    handle.take()
                })
                .collect::<Vec<_>>()
        };
        for handle in handles {
            let _ = handle.join();
        }
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .live
            .retain(|(pending, _)| !fenced(pending));
        FreshnessFence {
            registry: self,
            database,
        }
    }
}
