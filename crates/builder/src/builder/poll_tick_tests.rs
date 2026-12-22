// codechi:test zit
use std::time::{Duration, Instant};

use super::builder_test_support::{default_key, idle_shared, repo, OtherProcess};
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::drop_gone_roots::drop_gone_roots;
use super::poll_tick::poll_tick;
use crate::JobKind;
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};

#[test]
fn a_failed_hold_is_released_even_with_an_open_queued() {
    let (shared, _) = idle_shared("poll-tick-failed");
    let key = default_key("/failed");
    let hold = Hold { phase: HoldPhase::Failed("open failed".into()), ..Hold::opening(1) };
    shared.lock().holds.insert(key.clone(), hold);
    shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
    poll_tick(&shared, Instant::now());
    assert!(!shared.lock().holds.contains_key(&key));
}

#[test]
fn a_state_is_pushed_once_until_it_changes_with_its_holds_folder_and_an_opening_hold_not_at_all() {
    let (shared, _) = idle_shared("poll-tick-push");
    let root = repo("poll-tick-held");
    let held = root.to_str().unwrap();
    let alt = HoldKey { root: held.into(), folder: Some("cg-alt".into()) };
    for (generation, key) in [(1, default_key(held)), (3, alt)] {
        create_database(&root, key.folder.as_deref());
        shared.lock().holds.insert(key, Hold { phase: HoldPhase::Held, ..Hold::opening(generation) });
    }
    let opening = repo("poll-tick-opening");
    create_database(&opening, None);
    shared.lock().holds.insert(default_key(opening.to_str().unwrap()), Hold::opening(4));
    let first = poll_tick(&shared, Instant::now());
    let mut pushed: Vec<_> = first.iter().map(|(s, folder)| (s.root.as_str(), folder.as_deref())).collect();
    pushed.sort();
    assert_eq!(pushed, [(held, None), (held, Some("cg-alt"))]);
    assert!(poll_tick(&shared, Instant::now()).is_empty(), "no duplicate push");
    assert!(poll_tick(&shared, Instant::now()).is_empty());
    shared.lock().holds.get_mut(&default_key(held)).unwrap().last_pushed.as_mut().unwrap().watching = true;
    let default = first.into_iter().filter(|(_, folder)| folder.is_none()).collect::<Vec<_>>();
    assert_eq!(poll_tick(&shared, Instant::now()), default, "a changed state goes out again, for its hold alone");
}

fn create_database(root: &std::path::Path, folder: Option<&str>) {
    let path = ::store::location::database_path_in(root, crate::folder::index_folder(folder).as_deref());
    ::store::Store::open_writer(&path).unwrap().close().unwrap();
}

#[test]
fn a_held_root_with_no_database_or_job_is_released() {
    let (shared, _) = idle_shared("poll-tick-stale");
    let root = repo("poll-tick-stale-root");
    let key = default_key(root.to_str().unwrap());
    shared.lock().holds.insert(key.clone(), Hold { phase: HoldPhase::Held, ..Hold::opening(1) });
    assert!(poll_tick(&shared, Instant::now()).is_empty());
    assert!(!shared.lock().holds.contains_key(&key));
}

#[test]
fn a_held_overlay_whose_folder_is_gone_is_released_and_torn_down() {
    use crate::registry::{layer_path, register_project, registered_project_of, ProjectKind, RegisterOptions};

    let (shared, _) = idle_shared("poll-tick-gone");
    let base = repo("poll-tick-gone-base");
    let root = repo("poll-tick-gone-root");
    let options = RegisterOptions {
        base: Some(base.to_str().unwrap().into()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    };
    let state_dir = shared.options.state_dir.clone();
    let rec = register_project(&state_dir, &root, &options).unwrap();
    let layer = layer_path(&state_dir, &rec.root);
    assert!(layer.is_file());
    let key = default_key(&rec.root);
    shared.lock().holds.insert(key.clone(), Hold { phase: HoldPhase::Held, ..Hold::opening(1) });
    std::fs::remove_dir_all(&root).unwrap();
    poll_tick(&shared, Instant::now());
    assert!(!shared.lock().holds.contains_key(&key));
    assert_eq!(shared.lock().gone_roots.iter().cloned().collect::<Vec<_>>(), [rec.root.clone()]);
    assert!(registered_project_of(&state_dir, std::path::Path::new(&rec.root)).is_some());
    drop(drop_gone_roots(&shared, shared.lock()));
    assert!(shared.lock().gone_roots.is_empty());
    assert!(registered_project_of(&state_dir, std::path::Path::new(&rec.root)).is_none());
    assert!(!layer.exists());
}

#[test]
fn an_unbuilt_overlay_is_kept_only_while_its_open_is_queued() {
    use crate::registry::{register_project, ProjectKind, RegisterOptions};

    let (shared, _) = idle_shared("poll-tick-overlay");
    let base = repo("poll-tick-base");
    let root = repo("poll-tick-overlay-root");
    let options = RegisterOptions {
        base: Some(base.to_str().unwrap().into()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    };
    register_project(&shared.options.state_dir, &root, &options).unwrap();
    let key = default_key(root.to_str().unwrap());
    shared.lock().holds.insert(key.clone(), Hold::opening(1));
    shared.lock().queue.enqueue(JobKind::Open, &key.root, Some("other"), &[]).unwrap();
    poll_tick(&shared, Instant::now());
    assert!(!shared.lock().holds.contains_key(&key));
    shared.lock().holds.insert(key.clone(), Hold::opening(2));
    shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
    poll_tick(&shared, Instant::now());
    assert!(shared.lock().holds.contains_key(&key));
}

mod integration {
    use super::*;

    #[test]
    fn rit_a_foreign_retry_of_a_root_another_process_rebuilds_is_postponed_without_an_open_job() {
        let root = repo("rebuilt-poll-repo");
        let other = OtherProcess::start();
        let (shared, _) = idle_shared("rebuilt-poll");
        other.holds(&root, REBUILD_LOCK_FILE);
        create_database(&root, None);
        let key = root.to_string_lossy().into_owned();
        let start = Instant::now();
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Foreign { next_try: start };
        hold.caught_up = true;
        shared.lock().holds.insert(default_key(&key), hold);
        let later = start + Duration::from_secs(5);
        poll_tick(&shared, later);
        let state = shared.lock();
        assert_eq!(state.holds[&default_key(&key)].phase, HoldPhase::Foreign { next_try: later + shared.options.timing.own_retry });
        assert!(state.holds[&default_key(&key)].caught_up);
        assert!(state.queue.state().waiting.is_empty(), "no open is queued");
    }

    #[test]
    fn rit_a_foreign_hold_is_retried_after_own_retry_and_reopened_once_its_owner_is_gone() {
        let root = repo("poll-tick-foreign-repo");
        let (shared, _) = idle_shared("poll-tick-foreign");
        create_database(&root, None);
        let key = root.to_string_lossy().into_owned();
        let mut other = OtherProcess::start();
        other.holds(&root, WRITER_LOCK_FILE);
        let start = Instant::now();
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Foreign { next_try: start + Duration::from_secs(5) };
        shared.lock().holds.insert(default_key(&key), hold);

        poll_tick(&shared, start);
        assert_eq!(shared.lock().holds[&default_key(&key)].phase, HoldPhase::Foreign { next_try: start + Duration::from_secs(5) }, "not yet");
        let later = start + Duration::from_secs(5);
        poll_tick(&shared, later);
        assert_eq!(
            shared.lock().holds[&default_key(&key)].phase,
            HoldPhase::Foreign { next_try: later + shared.options.timing.own_retry },
            "the owner lives: tried again later, and no job queued"
        );
        assert!(shared.lock().queue.state().waiting.is_empty());

        other.0.kill().unwrap();
        other.0.wait().unwrap();
        poll_tick(&shared, later + Duration::from_secs(1));
        let state = shared.lock();
        assert_eq!(state.holds[&default_key(&key)].phase, HoldPhase::Opening);
        assert_eq!(state.queue.state().waiting.iter().map(|job| job.kind).collect::<Vec<_>>(), [JobKind::Open]);
    }
}
