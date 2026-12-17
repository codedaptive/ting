use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current", move || {
        let f = Fixture::new("wire-reader", true);
        f.change_worktree();
        f.interrupted();
        let mut opts = client_options(&f.state, Duration::from_secs(20));
        opts.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
        let guard = TestClient::start(opts);
        let client = guard.client.as_ref().unwrap();
        let root = f.worktree.to_str().unwrap();
        assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.into() });
        client.caught_up(root);
        // Stage a stopped build after the hold, so the reader must actually ask the running builder.
        let layer = LayeredStore::open(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
        layer.set_metadata(OVERLAY_BUILD_KEY, "1", 1_000).unwrap();
        drop(layer);
        assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Marked));
        assert_eq!(client.layer_ready(&f.state, &f.worktree), LayerReadiness::Current);
        assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Current));
    });

    cases.check("zit_reader_with_no_builder_reports_not_current", move || {
        let f = Fixture::new("wire-no-builder", true);
        f.change_worktree();
        f.interrupted();
        let guard = TestClient::start(client_options(&f.state, Duration::from_secs(20)));
        let client = guard.client.as_ref().unwrap();
        assert!(matches!(client.layer_ready(&f.state, &f.worktree), LayerReadiness::NotCurrent(_)));
        let layer = LayeredStore::open_reader(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
        assert_eq!(layer.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
    });

    cases.check("zit_sync_paths_cancel_keeps_own_mark_until_full_walk", move || {
        let f = Fixture::new("sync-paths-cancel-own-mark", true);
        let vcs = GitVcs::default();
        let path = database_path(&f.worktree);
        let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
        let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
            &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success);
        drop(handle);
        write(&f.worktree, "edit.rs", "pub fn edit_again() {}\n");
        write(&f.worktree, "dirty.rs", "pub fn dirty_again() {}\n");
        let changes = ::watcher_bursts::ChangeSet { changed: vec!["edit.rs".into(), "dirty.rs".into()], ..Default::default() };
        let handle = LayeredStore::open(&path, f.base_reader()).unwrap().into_store();
        let cancel = AtomicBool::new(false);
        let mut progress = |p: &IndexProgress| {
            if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let result = ::index_engine::sync_paths(&f.worktree, &handle, &changes, &options(&vcs),
            None, &mut NoSearchSink, &mut progress, Some(&cancel)).unwrap();
        assert!(result.cancelled);
        assert!(!result.success);
        assert!(cancel.load(Ordering::SeqCst));
        assert_eq!(handle.own_completion().unwrap(), ::graph_data::IndexCompletion::Incomplete);
        let result = ::index_engine::sync_paths(&f.worktree, &handle, &Default::default(), &options(&vcs),
            None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!(result.files_checked, 4);
        assert_eq!(handle.own_completion().unwrap(), ::graph_data::IndexCompletion::Complete);
    });
}
