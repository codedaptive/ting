use std::sync::Arc;

use super::status_view::StatusView;
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn status_view(&self) -> Arc<StatusView> {
        self.status.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
