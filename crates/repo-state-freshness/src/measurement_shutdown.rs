//! Stop all live measurements before joining any, including workers whose callers already timed out.

use std::sync::PoisonError;

use super::measurement_registry::MeasurementRegistry;

impl MeasurementRegistry {
    pub(super) fn end(&self) {
        // Serialize shutdowns; no holder of state waits on a native worker call, since end releases it before joining.
        let _ending = self.ending.lock().unwrap_or_else(PoisonError::into_inner);
        let handles = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.ending = true;
            for (pending, _) in &state.live {
                pending.settle(Ok(None));
            }
            state.pending.clear();
            state
                .live
                .iter_mut()
                .filter_map(|(_, handle)| handle.take())
                .collect::<Vec<_>>()
        };
        for handle in handles {
            let _ = handle.join();
        }
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.live.clear();
        state.ending = false;
    }
}
