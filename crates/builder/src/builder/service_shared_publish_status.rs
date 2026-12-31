use std::sync::Arc;

use super::service_state::ServiceState;
use super::status_view::StatusView;
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn publish_status(&self, state: &ServiceState) {
        let mut next = Arc::new(StatusView::new(state));
        std::mem::swap(&mut *self.status.lock().unwrap_or_else(|e| e.into_inner()), &mut next);
    }
}
