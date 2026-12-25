use std::path::Path;
use std::sync::PoisonError;

use super::measurement_registry::MeasurementRegistry;

impl MeasurementRegistry {
    pub(super) fn end_of(&self, database: &Path) {
        let _ending = self.ending.lock().unwrap_or_else(PoisonError::into_inner);
        let handles = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let handles = state
                .live
                .iter_mut()
                .filter(|(pending, _)| pending.database() == database)
                .filter_map(|(pending, handle)| {
                    pending.settle(Ok(None));
                    handle.take()
                })
                .collect::<Vec<_>>();
            state
                .pending
                .retain(|(_, pending)| pending.database() != database);
            handles
        };
        for handle in handles {
            let _ = handle.join();
        }
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state
            .live
            .retain(|(pending, handle)| handle.is_some() || pending.database() != database);
    }
}
