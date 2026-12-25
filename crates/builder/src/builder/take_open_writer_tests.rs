// codechi:test zit
mod integration {
    use super::super::builder_test_support::{default_key, idle_shared, repo, OtherProcess};
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use super::super::job_clock::JobClock;
    use super::super::job_deadline::job_deadline;
    use super::super::take_open_writer::take_open_writer;
    use crate::JobKind;
    use ::host_lock::writer::{read_writer_lock, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};

    #[test]
    fn an_open_takes_the_writer_or_hands_the_hold_to_its_other_writer() {
        for (case, overlay, held_elsewhere, taken, failure_kept) in [
            ("overlay", true, None, true, false),
            ("flat folder", false, None, true, true),
            ("writer held", true, Some(WRITER_LOCK_FILE), false, true),
            ("rebuild running", false, Some(REBUILD_LOCK_FILE), false, true),
        ] {
            let root = repo(&format!("take-open-writer-{case}"));
            let (shared, _) = idle_shared(&format!("take-open-writer-{case}"));
            let _other = held_elsewhere.map(|lock_file| {
                let other = OtherProcess::start();
                other.holds(&root, lock_file);
                other
            });
            let key = default_key(root.to_string_lossy());
            {
                let mut state = shared.lock();
                state.holds.insert(key.clone(), Hold::opening(1));
                state.layer_failures.insert(key.clone(), "old".into());
                state.job_clocks.insert("open".into(), JobClock {
                    kind: JobKind::Open,
                    root: key.root.clone(),
                    started_ms: 0,
                    deadline: job_deadline(JobKind::Open, &shared.options.timing),
                    ended: false,
                    stopped_ms: None,
                    stop: None,
                });
            }
            assert_eq!(take_open_writer(&shared, "open", &key.root, &key, 1, overlay), Ok(taken), "{case}");
            let ours = read_writer_lock(&root, WRITER_LOCK_FILE).is_some_and(|writer| writer.pid == std::process::id());
            assert_eq!(ours, taken, "{case}");
            let state = shared.lock();
            assert_eq!(matches!(state.holds[&key].phase, HoldPhase::Foreign { .. }), !taken, "{case}");
            assert_eq!(state.job_clocks["open"].ended, !taken, "{case}");
            assert_eq!(state.layer_failures.contains_key(&key), failure_kept, "{case}");
        }
    }
}
