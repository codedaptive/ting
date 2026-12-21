// codechi:test zut
use super::builder_test_support::{default_key, idle_shared};
use super::drop_gone_job::drop_gone_job;
use super::hold::Hold;
use crate::JobKind;

#[test]
fn drop_gone_job_settles_only_jobs_that_need_a_missing_root() {
    for (kind, exists, expected, end) in [
        (JobKind::ColdBuild, false, true, Some("cold-build")),
        (JobKind::CatchUp, false, true, Some("catch-up")),
        (JobKind::ColdBuild, true, false, None),
        (JobKind::MaintainRemoveGone, false, false, None),
    ] {
        let (shared, record) = idle_shared("drop-gone-job");
        let dir = &shared.options.state_dir;
        let key = default_key(if exists { dir.clone() } else { dir.join("gone") }.display().to_string());
        let mut state = shared.lock();
        state.queue.enqueue(kind, &key.root, None, &[]).unwrap();
        let job = state.queue.lease_next().unwrap();
        if kind == JobKind::ColdBuild {
            state.building.insert(key.clone());
        }
        if kind == JobKind::CatchUp {
            let mut hold = Hold::opening(1);
            hold.catch_up_over = Some(7);
            state.holds.insert(key.clone(), hold);
        }

        let (state, dropped) = drop_gone_job(&shared, state, &job);

        assert_eq!(dropped, expected, "{kind:?} exists={exists}");
        assert_eq!(state.building.contains(&key), exists, "{kind:?}");
        if kind == JobKind::CatchUp {
            assert_eq!(state.holds[&key].catch_up_over, None);
            assert_eq!(state.holds[&key].catch_up_failed_over, None);
        }
        let lines = record.jobs.all();
        if let Some(name) = end {
            assert!(state.queue.state().running.is_empty());
            assert!(state.queue.state().waiting.is_empty());
            assert_eq!(lines.len(), 1, "{lines:?}");
            let root = &key.root;
            assert!(lines[0].ends_with(&format!(" job end {name} {root} failed: {root} is gone")), "{lines:?}");
        } else {
            assert_eq!(state.queue.state().running, [job]);
            assert!(lines.is_empty(), "{lines:?}");
        }
    }
}
