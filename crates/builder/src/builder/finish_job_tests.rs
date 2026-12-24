// codechi:test zit
use super::builder_test_support::idle_shared;
use super::finish_job::finish_job;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::StepOutcome;
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use crate::MAINTENANCE_ROOT;
use ::index::new_index_result;
use super::builder_test_support::default_key;

#[test]
fn a_catch_up_that_ran_marks_its_hold_caught_up_and_its_waiters_get_the_outcome() {
    let (shared, _) = idle_shared("finish-catch-up");
    let mut state = shared.lock();
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Held;
    hold.catch_up_owed = true;
    hold.catch_up_failed_over = Some("7".to_string());
    state.holds.insert(default_key("/r"), hold);
    let id = state.queue.enqueue(JobKind::CatchUp, "/r", None, &[]).unwrap();
    state.waiters.insert(id.clone(), 1);
    let job = state.queue.lease_next().unwrap();
    assert!(finish_job(&mut state, &job, Ok(None), None).is_empty());
    assert!(state.holds[&default_key("/r")].caught_up);
    assert_eq!(state.holds[&default_key("/r")].catch_up_failed_over, None);
    assert!(!state.holds[&default_key("/r")].catch_up_owed);
    assert_eq!(state.outcomes.get(&id), Some(&Ok(None)));
    assert!(state.queue.state().running.is_empty());
}

#[test]
fn a_contended_catch_up_is_retried_and_not_yet_caught_up_and_an_unwaited_outcome_is_not_kept() {
    let (shared, _) = idle_shared("finish-contended");
    let mut state = shared.lock();
    state.holds.insert(default_key("/r"), Hold::opening(1));
    state.queue.enqueue(JobKind::CatchUp, "/r", None, &[]).unwrap();
    let job = state.queue.lease_next().unwrap();
    let notes = finish_job(&mut state, &job, Err(WatchSyncError::LockUnavailable("held".into())), None);
    assert!(notes.is_empty(), "{notes:?}");
    assert!(!state.holds[&default_key("/r")].caught_up, "the retry still owes the catch-up");
    assert_eq!(state.queue.state().waiting.len(), 1, "the retry waits in the queue");
    assert!(state.outcomes.is_empty());
}

#[test]
fn a_catch_up_that_failed_for_good_is_owed_to_the_next_request_and_says_why() {
    let (shared, _) = idle_shared("finish-failed");
    let mut state = shared.lock();
    let mut hold = Hold::opening(1);
    hold.catch_up_over = Some("7".to_string());
    state.holds.insert(default_key("/r"), hold);
    state.queue.enqueue(JobKind::CatchUp, "/r", None, &[]).unwrap();
    let job = state.queue.lease_next().unwrap();
    let notes = finish_job(&mut state, &job, Err(WatchSyncError::Failed("disk full".into())), None);
    assert_eq!(notes, ["Catch-up sync failed for /r: disk full"]);
    assert!(!state.holds[&default_key("/r")].caught_up);
    assert!(state.holds[&default_key("/r")].catch_up_owed);
    assert_eq!(state.holds[&default_key("/r")].catch_up_failed_over, Some("7".to_string()));
    assert!(state.queue.state().waiting.is_empty(), "no retry without a further request");
}

#[test]
fn a_deadline_stopped_catch_up_without_writes_owes_nothing_but_records_the_failed_revision() {
    let (shared, _) = idle_shared("finish-stopped-catch-up");
    let mut state = shared.lock();
    let mut hold = Hold::opening(1);
    hold.catch_up_over = Some("7".to_string());
    hold.catch_up_failed_over = Some("6".to_string());
    state.holds.insert(default_key("/r"), hold);
    state.queue.enqueue(JobKind::CatchUp, "/r", None, &[]).unwrap();
    let job = state.queue.lease_next().unwrap();
    finish_job(&mut state, &job, Ok(None), Some("stopped"));
    assert!(!state.holds[&default_key("/r")].catch_up_owed);
    assert_eq!(state.holds[&default_key("/r")].catch_up_failed_over, Some("7".to_string()));
}

#[test]
fn a_maintenance_job_with_no_waiter_leaves_no_step_outcome() {
    let (shared, _) = idle_shared("finish-maintenance-unwaited");
    let mut state = shared.lock();
    state.queue.enqueue(JobKind::MaintainPins, MAINTENANCE_ROOT, None, &[]).unwrap();
    let job = state.queue.lease_next().unwrap();
    state.maintenance.insert(job.id.clone(), StepOutcome::NotAvailable("not ported".into()));
    finish_job(&mut state, &job, Err(WatchSyncError::Failed("not available: not ported".into())), None);
    assert!(state.maintenance.is_empty(), "nobody waits for it: {:?}", state.maintenance);
    assert!(state.outcomes.is_empty());
}

#[test]
fn a_maintenance_job_with_a_waiter_keeps_its_step_outcome_for_it() {
    let (shared, _) = idle_shared("finish-maintenance-waited");
    let mut state = shared.lock();
    let id = state.queue.enqueue(JobKind::MaintainCleanUp, MAINTENANCE_ROOT, None, &[]).unwrap();
    state.waiters.insert(id.clone(), 1);
    let job = state.queue.lease_next().unwrap();
    state.maintenance.insert(id.clone(), StepOutcome::Done("removed 0 finished rows".into()));
    finish_job(&mut state, &job, Ok(None), None);
    assert_eq!(state.maintenance.get(&id), Some(&StepOutcome::Done("removed 0 finished rows".into())));
    assert_eq!(state.outcomes.get(&id), Some(&Ok(None)));
}

#[test]
fn a_cold_build_whose_waiter_has_gone_leaves_no_build_result() {
    let (shared, _) = idle_shared("finish-cold-build-unwaited");
    let mut state = shared.lock();
    state.queue.enqueue(JobKind::ColdBuild, "/r", None, &[]).unwrap();
    let job = state.queue.lease_next().unwrap();
    state.builds.insert(job.id.clone(), new_index_result(1, 0.0));
    finish_job(&mut state, &job, Ok(None), None);
    assert!(state.builds.is_empty(), "nobody waits for it: {:?}", state.builds);
}

#[test]
fn a_retried_catch_up_moves_its_waiters_to_the_retry_and_keeps_no_outcome_for_itself() {
    let (shared, _) = idle_shared("finish-retried-waiters");
    let mut state = shared.lock();
    state.holds.insert(default_key("/r"), Hold::opening(1));
    let id = state.queue.enqueue(JobKind::CatchUp, "/r", None, &[]).unwrap();
    state.waiters.insert(id.clone(), 2);
    let job = state.queue.lease_next().unwrap();
    finish_job(&mut state, &job, Err(WatchSyncError::LockUnavailable("held".into())), None);
    let retry = state.queue.state().waiting[0].id.clone();
    assert_ne!(retry, id);
    assert_eq!(state.waiters.get(&retry), Some(&2), "both waiters are counted on the retry");
    assert_eq!(state.retries.get(&id), Some(&retry));
    assert!(state.outcomes.is_empty(), "no outcome for the failed job: {:?}", state.outcomes);
    assert!(!state.holds[&default_key("/r")].caught_up);
}

#[test]
fn deadline_stops_record_layer_build_failures() {
    let stopped = "cold-build job stopped at its deadline of 100 ms (CCTING_COLD_BUILD_DEADLINE_MS); the next sync finishes its work";
    for (kind, expected) in [
        (JobKind::Open, Some(stopped)),
        (JobKind::Seed, Some(stopped)),
        (JobKind::ColdBuild, Some(stopped)),
        (JobKind::CatchUp, None),
    ] {
        let (shared, _) = idle_shared("finish-deadline-layer");
        let mut state = shared.lock();
        let key = default_key("/r");
        if kind == JobKind::Open {
            state.layer_failures.insert(key.clone(), "open of /r stopped at its deadline; the next open resumes the layer".into());
        }
        state.queue.enqueue(kind, "/r", None, &[]).unwrap();
        let job = state.queue.lease_next().unwrap();
        finish_job(&mut state, &job, Ok(None), Some(stopped));
        assert_eq!(state.layer_failures.get(&key).map(String::as_str), expected, "{kind:?}");
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_rebuild_mark_follows_a_retry_without_waiters_and_ends_even_with_waiters() {
        for (kind, waiting) in [(JobKind::CatchUp, false), (JobKind::ColdBuild, true)] {
            let (shared, _) = idle_shared("finish-rebuild");
            let mut state = shared.lock();
            let id = state.queue.enqueue(kind, "/r", None, &[]).unwrap();
            state.rebuild_jobs.insert(id.clone());
            if waiting {
                state.waiters.insert(id.clone(), 1);
            }
            let job = state.queue.lease_next().unwrap();
            finish_job(&mut state, &job, Err(WatchSyncError::LockUnavailable("held".into())), None);
            assert!(!state.rebuild_jobs.contains(&id));
            if waiting {
                assert!(state.rebuild_jobs.is_empty());
            } else {
                assert!(state.rebuild_jobs.contains(&state.queue.state().waiting[0].id));
            }
        }
    }
}
