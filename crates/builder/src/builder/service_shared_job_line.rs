use super::{format_job_line, JobEvent};
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn job_line(&self, event: &JobEvent) {
        (self.options.job_log)(&format_job_line(event, self.options.clock.now_ms()));
    }
}
