// codechi:test zit
use super::builder_test_support::idle_shared;
use super::end_job_clock::end_job_clock;
use super::job_clock::JobClock;
use super::job_deadline::job_deadline;
use super::poll_deadlines::poll_deadlines;
use crate::JobKind;

#[test]
fn ending_a_job_clock_voids_its_stop_only_for_a_committed_job_and_no_later_deadline_stamps_it() {
    for (case, stamped, committed, stands, after) in [
        ("live", None, false, false, None),
        ("stopped", Some("stopped"), false, true, Some("stopped")),
        ("stopped then committed", Some("stopped"), true, false, None),
        ("committed", None, true, false, None),
    ] {
        let (shared, _) = idle_shared("end-job-clock");
        {
            let mut state = shared.lock();
            for id in ["ended", "other"] {
                state.job_clocks.insert(id.into(), JobClock {
                    kind: JobKind::ColdBuild,
                    root: "/r".into(),
                    started_ms: 0,
                    deadline: job_deadline(JobKind::ColdBuild, &shared.options.timing),
                    ended: false,
                    stopped_ms: None,
                    stop: stamped.map(str::to_owned),
                });
            }
            assert_eq!(end_job_clock(&mut state, "ended", committed), stands, "{case}");
            assert!(!end_job_clock(&mut state, "absent", committed), "{case}");
        }
        poll_deadlines(&shared);
        let state = shared.lock();
        assert!(state.job_clocks["ended"].ended, "{case}");
        assert_eq!(state.job_clocks["ended"].stop.as_deref(), after, "{case}");
        assert!(!state.job_clocks["other"].ended, "{case}");
        assert!(state.job_clocks["other"].stop.is_some(), "{case}");
        assert!(!state.job_clocks.contains_key("absent"), "{case}");
    }
}
