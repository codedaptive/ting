use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::service_shared::ServiceShared;

pub(super) fn job_gate_wait(shared: &ServiceShared, cancel: &AtomicBool) {
    let Some(path) = (shared.options.env)("CCTING_BUILDER_PROCESS_TEST_JOB_GATE") else {
        return;
    };
    let mut state = shared.lock();
    while !state.stopping && !cancel.load(Ordering::Acquire) && !Path::new(&path).exists() {
        state = shared.wait(state, Duration::from_millis(25));
    }
}
