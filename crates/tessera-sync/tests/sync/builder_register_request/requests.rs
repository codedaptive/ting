use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_register_over_a_held_seeded_root_drops_its_index_and_builds_the_overlay", move || {
        let f = Fixture::new("register-request-overlay");
        write(&f.root, "a.rs", "pub fn worktree_marker() {}\n");
        let guard = f.client(None);
        let client = guard.client.as_ref().unwrap();
        let _hang = held(client, &f);
        let record = client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
        assert_eq!(record.root, f.root());
        assert_eq!(record, registered_project_of(&f.state, &f.root).unwrap());
        let layer = project_layer_of(&f.state, &f.root).unwrap();
        assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Overlay, f.base()));
        assert_eq!(writer_pid(&f.root), client.pid());
        let overlay = f.overlay();
        assert!(!overlay.nodes_by_name("worktree_marker").unwrap().is_empty());
        // Through the overlay's merged view: the dropped index's seed nonce is gone. read_seed_nonce cannot show it, since
        // its plain reader refuses an overlay (OverlayNeedsBase) and it answers None.
        assert_ne!(overlay.metadata(SEED_NONCE_KEY).unwrap().as_deref(), Some(f.nonce.as_str()));
        assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Ready { root: f.root().into() });
    });

    cases.check("zit_an_index_layer_over_a_seeded_copy_cold_builds_and_answers", move || {
        let f = Fixture::new("register-request-index");
        write(&f.root, "a.rs", "pub fn cold_build_marker() {}\n");
        let gate = f.tree.root.join("release-cold-build");
        let guard = f.client(Some(&gate));
        let client = guard.client.as_ref().unwrap();
        let _hang = held(client, &f);
        let record = client.register(f.root(), f.base(), ProjectKind::Index).unwrap();
        assert_eq!(record.root, f.root());
        let layer = project_layer_of(&f.state, &f.root).unwrap();
        assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Index, f.base()));
        assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Building { root: f.root().into() });
        std::fs::write(&gate, "").unwrap();
        ready(client, f.root());
        client.caught_up(f.root());
        assert!(wait_until(|| job_ended_ok(&f.state, "cold-build", f.root())), "{:?}", builder_log(&f.state));
        assert_ne!(read_seed_nonce(&f.root, None).as_deref(), Some(f.nonce.as_str()));
        let index = Store::open_reader(&database_path(&f.root)).unwrap();
        assert!(!index.nodes_by_name("cold_build_marker").unwrap().is_empty());
    });

    cases.check("zit_index_registration_with_auto_seed_disabled_leaves_no_build_or_locks", move || {
        let f = Fixture::new("register-request-index-no-seed");
        let mut options = client_options(&f.state, Duration::from_secs(20));
        options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
        options.envs.push(("CCTING_NO_AUTO_SEED".into(), "1".into()));
        let guard = TestClient::start(options);
        let client = guard.client.as_ref().unwrap();
        let _hang = held(client, &f);
        let before = builder_log(&f.state).len();

        let record = client.register(f.root(), f.base(), ProjectKind::Index).unwrap();
        assert_eq!(record.root, f.root());
        assert_eq!(read_writer_lock(&f.root, REBUILD_LOCK_FILE), None);
        assert_eq!(read_writer_lock(&f.root, WRITER_LOCK_FILE), None);
        assert_eq!(client.ensure(f.root(), None), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert!(!builder_log(&f.state)[before..].iter().any(|line|
            line.contains(&format!(" job start cold-build {}", f.root()))
                || line.contains(&format!(" job start open {}", f.root()))));

        client.stop();
        assert!(wait_until(|| queue_lease_free(&f.state)), "{:?}", builder_log(&f.state));
        let queue = BuilderQueue::open(&f.state, Arc::new(SystemClock)).unwrap().state();
        assert!(queue.waiting.iter().chain(queue.running.iter()).all(|job| job.root != f.root()));
    });

    refusal_cases(cases);
}
