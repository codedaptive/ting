use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn log(&self, line: &str) {
        (self.options.log)(line);
    }
}
