use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn notify(&self) {
        self.changed.notify_all();
    }
}
