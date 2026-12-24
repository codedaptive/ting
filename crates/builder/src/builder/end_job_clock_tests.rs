// codechi:test zit
use super::builder_test_support::idle_shared;
use super::end_job_clock::end_job_clock;
use super::job_clock::JobClock;
use super::job_deadline::job_deadline;
use crate::JobKind;

#[test]
fn ending_a_job_clock_marks_only_that_job_ended() {
    let (shared, _) = idle_shared("end-job-clock");
    let mut state = shared.lock();
    for id in ["ended", "other"] {
        state.job_clocks.insert(id.into(), JobClock {
            kind: JobKind::Seed,
            root: "/r".into(),
            started_ms: 0,
            deadline: job_deadline(JobKind::Seed, &shared.options.timing),
            ended: false,
            stopped_ms: None,
            stop: None,
        });
    }
    end_job_clock(&mut state, "ended");
    end_job_clock(&mut state, "absent");
    assert!(state.job_clocks["ended"].ended);
    assert!(!state.job_clocks["other"].ended);
    assert!(!state.job_clocks.contains_key("absent"));
}
