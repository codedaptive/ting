use super::*;

/// A child launched by the client re-enters this test with its own state directory.
#[test]
fn ensure_builds_then_holds() {
    if std::env::var_os(BUILDER_STATE_DIR).is_some() {
        return rit_builder_child();
    }
    let tree = temp_tree("builder-process");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(client_options(&state, Duration::from_secs(20)));
    let client = guard.client.as_ref().unwrap();

    assert_eq!(client.ensure(&root, None), EnsureOutcome::Building { root: root.clone() });
    assert!(wait_until(|| job_ended_ok(&state, "cold-build", &root)), "{:?}", builder_log(&state));
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });
    client.caught_up(&root);
    let pid = client.pid().expect("the builder runs");
    assert_ne!(pid, std::process::id());
    assert_eq!(writer_pid(&repo), Some(pid), "the builder holds writer.pid");
    assert_eq!(builder_pid_file(&state), Some(u64::from(pid)), "builder.pid names it");
    assert!(wait_until(|| client.freshness(&root).is_some_and(|f| f.watching)));

    client.stop();
    assert_eq!(client.pid(), None);
    // writer.pid may outlive the exit (teardown is bounded by HOLD_TEARDOWN, then process::exit); release_root
    // freeing it is proven in crates/builder/src/builder/release_root_tests.rs:30 and :70.
    assert_eq!(builder_pid_file(&state), None);
}

pub(super) fn cases(cases: &mut crate::Cases) {
    for (name, folder, quiet) in [
        ("default-quiet", None, true),
        ("default-loud", None, false),
        ("named-quiet", Some("cg-alt"), true),
        ("named-loud", Some("cg-alt"), false),
    ] {
        cases.check(&format!("index-in-{name}"), move || {
            let tree = temp_tree(&format!("index-in-{name}"));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = TestClient::start(client_options(&tree.root.join("state"), LIMIT));
            let client = guard.client.as_ref().unwrap();
            assert!(matches!(client.init_in(root, folder).unwrap(), ::builder_protocol::InitAnswer::Built { .. }), "{name}");
            let selected = ::store_location::index_dir_in(&repo, folder);
            let other = ::store_location::index_dir_in(&repo, if folder.is_some() { None } else { Some("cg-alt") });
            std::fs::create_dir_all(&other).unwrap();
            std::fs::write(selected.join("errors.log"), b"selected\n").unwrap();
            std::fs::write(other.join("errors.log"), b"other\n").unwrap();
            let answer = client.index_in(root, folder, quiet).unwrap();
            assert!(answer.success, "{name}: {answer:?}");
            assert_eq!(std::fs::read(other.join("errors.log")).unwrap(), b"other\n", "{name}");
            if quiet {
                assert_eq!(std::fs::read(selected.join("errors.log")).unwrap(), b"selected\n", "{name}");
            } else {
                assert!(!selected.join("errors.log").exists(), "{name}");
            }
        });
    }

    #[cfg(unix)]
    cases.check("the_hang_watchdog_kills_a_child_that_outlives_its_bound", move || {
        let mut child = TestChild(Command::new("sleep").arg("60").spawn().unwrap());
        let _watchdog = kill_after(child.0.id(), Duration::from_millis(50));

        let status = exit_within(&mut child, LIMIT).expect("the watchdog killed the child within LIMIT");
        assert_eq!((status.code(), status.signal()), (None, Some(9)), "the child died of SIGKILL: {status:?}");
    });

    cases.check("a_cancelled_watchdog_leaves_the_child_alone", move || {
        let mut child = TestChild(Command::new("sleep").arg("60").spawn().unwrap());
        // A bound far above load gives a scheduler-delayed cancellation time to arrive before the timeout.
        // If cancellation is ignored, the watchdog attempts a kill at `LIMIT`, within the `CHILD_HANG` guard.
        let (cancel, watchdog, ended) = kill_after(child.0.id(), LIMIT);
        drop(cancel);

        // Disconnection marks the watchdog's exit path, after any kill attempt; joining checks its result and panic status.
        assert_eq!(ended.recv_timeout(CHILD_HANG), Err(RecvTimeoutError::Disconnected), "hang guard: the watchdog ran on");
        assert!(!watchdog.join().expect("the watchdog thread panicked"), "the cancelled watchdog sent no kill");
        assert_eq!(child.0.try_wait().unwrap(), None, "the cancelled watchdog left it running");
    });

    cases.check("rit_a_real_builder_answers_clean_up_queue_with_zero_removed_and_keeps_its_queue", move || {
        let tree = temp_tree("builder-process-clean-up");
        let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let guard = TestClient::start(client_options(&state, Duration::from_secs(20)));
        let client = guard.client.as_ref().unwrap();
        assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });
        client.caught_up(&root);

        assert_eq!(client.clean_up_queue(), Ok(0));

        // The finished catch-up job's row is not visible through the public `BuilderQueue`; the file and the empty
        // queue a next builder reopens are.
        client.stop();
        // The child can exit while its bounded teardown still holds the queue; the lease is free once released or past
        // the TTL.
        assert!(
            wait_until(|| queue_lease_free(&state)),
            "the builder child released its queue lease: {:?}",
            builder_log(&state)
        );
        assert!(state.join(BUILDER_QUEUE_FILENAME).is_file(), "the queue file stays");
        let reopened = BuilderQueue::open(&state, Arc::new(SystemClock)).unwrap();
        assert_eq!(reopened.state(), QueueState::default(), "no finished job comes back to run");
    });
}
