// codechi:test rit
use std::sync::Arc;
use std::time::Duration;

use super::builder_test_support::idle_shared_with;
use super::JobEvent;
use crate::JobKind;
use crate::QueueClock;

struct Fixed;

impl QueueClock for Fixed {
    fn now_ms(&self) -> u64 {
        951_782_400_000
    }
}

#[test]
fn a_job_line_is_stamped_by_the_options_clock_and_a_log_line_goes_out_as_given() {
    let (shared, recorded) = idle_shared_with("service-shared-lines", |options| options.clock = Arc::new(Fixed));
    shared.job_line(&JobEvent::Start { kind: JobKind::Sync, root: "/r".into() });
    shared.log("a diagnostic");
    assert_eq!(recorded.jobs.all(), ["2000-02-29T00:00:00.000Z job start sync /r"]);
    assert_eq!(recorded.logs.all(), ["a diagnostic"]);
}

mod integration {
    use super::*;

    #[test]
    fn a_wait_ends_at_its_timeout_with_the_lock_taken_again() {
        let (shared, _) = idle_shared_with("service-shared-wait", |_| {});
        let state = shared.wait(shared.lock(), Duration::from_millis(1));
        assert!(!state.stopping);
    }
}
