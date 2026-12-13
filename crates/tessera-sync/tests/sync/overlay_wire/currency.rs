use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_overlay_without_own_commit_reads_stale", move || {
        let f = Fixture::new("wire-no-own-commit", true);
        let path = database_path(&f.worktree);
        let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
        layer.begin_index_job(1_000).unwrap();
        layer.write_batch_with_metadata(&StoreBatch::default(), &[
            (::store_schema::BASE_CONTENT_REVISION_KEY, &f.base.content_revision().unwrap().to_string()),
        ], 1_000).unwrap();
        layer.into_store().finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
        let layer = LayeredStore::open_reader(&path, f.base_reader()).unwrap();
        assert_eq!(::index_overlay::overlay_currency_of(&layer).unwrap(), OverlayCurrency::Stale);
        assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Stale));
    });

    cases.check("zit_unsettled_refresh_over_incomplete_base_never_takes_a_pin", move || {
        let f = Fixture::new("refresh-incomplete", true);
        f.change_worktree();
        let existing = database_path(&f.worktree);
        let vcs = GitVcs::default();
        let layer = LayeredStore::create(&existing, f.base_reader()).unwrap();
        let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
            &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert!(handle.nodes_by_file("edit.rs").unwrap().iter().any(|node| node.name == "edited"));
        let before_rows = snapshot(&handle);
        drop(handle);
        let layer = LayeredStore::open_reader(&existing, f.base_reader()).unwrap();
        let before_pin = layer.own_metadata(::store_schema::BASE_CONTENT_REVISION_KEY).unwrap();
        assert!(before_pin.is_some());
        assert_eq!(layer.own_completion().unwrap(), ::store_types::IndexCompletion::Complete);
        drop(layer);
        f.base.begin_index_job(2_000).unwrap();
        let before = std::fs::read(&existing).unwrap();
        for path in [&existing, &f._tree.root.join("missing.db")] {
            let answer = catch_up_overlay(path, f.base_reader(), &vcs, &f.worktree,
                true, &options(&vcs), &mut |_| {}, None);
            assert!(matches!(answer, Err(OverlayError::BaseMoving)));
            if path == &existing {
                assert_eq!(std::fs::read(path).unwrap(), before);
                let layer = LayeredStore::open_reader(path, f.base_reader()).unwrap();
                assert_eq!(layer.own_metadata(::store_schema::BASE_CONTENT_REVISION_KEY).unwrap(), before_pin);
                assert_eq!(layer.own_completion().unwrap(), ::store_types::IndexCompletion::Complete);
                assert_eq!(snapshot(&layer.into_store()), before_rows);
            } else {
                assert!(!path.exists());
            }
        }
    });

    cases.check("zit_rebuild_cut_after_clear_leaves_layer_incomplete", move || {
        let f = Fixture::new("rebuild-cut-after-clear", true);
        f.change_worktree();
        let path = database_path(&f.worktree);
        let vcs = GitVcs::default();
        let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
        let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
            &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success);
        drop(handle);
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute_batch("CREATE TABLE test_cleared (value INTEGER);
            CREATE TRIGGER test_after_clear AFTER DELETE ON project_metadata
            WHEN OLD.key = 'base_content_revision'
            BEGIN INSERT INTO test_cleared VALUES (1); END;
            CREATE TRIGGER test_cut_before_build BEFORE INSERT ON project_metadata
            WHEN NEW.key = 'index_incomplete' AND EXISTS (SELECT 1 FROM test_cleared)
            BEGIN SELECT RAISE(FAIL, 'cut after clear'); END;").unwrap();
        drop(raw);
        let result = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
            true, &options(&vcs), &mut |_| {}, None);
        assert!(result.is_err());
        let raw = rusqlite::Connection::open(&path).unwrap();
        assert_eq!(raw.query_row("SELECT count(*) FROM test_cleared", [], |row| row.get::<_, i64>(0)).unwrap(), 1);
        // An unpinned layer refuses its completion read; restore only the pin to inspect the surviving mark.
        raw.execute("INSERT INTO project_metadata (key, value, updated_at) VALUES ('base_content_revision', ?1, 1000)",
            [f.base.content_revision().unwrap().to_string()]).unwrap();
        drop(raw);
        let layer = LayeredStore::open_reader(&path, f.base_reader()).unwrap();
        assert_eq!(layer.own_completion().unwrap(), ::store_types::IndexCompletion::Incomplete);
    });

    cases.check("zit_writer_open_finishes_a_stopped_overlay_build", move || {
        let f = Fixture::new("wire-writer", true);
        f.change_worktree();
        f.interrupted();
        let vcs = GitVcs::default();
        let fresh = LayeredStore::create(&f._tree.root.join("fresh.db"), f.base_reader()).unwrap();
        let (fresh, result) = build_overlay(fresh, f.base.content_revision().unwrap(), &vcs, &f.worktree,
            &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success);
        let (mut wire, _, serving) = in_process(&f.state);
        let root = f.worktree.to_str().unwrap();
        let reply = wire.request("ensure", serde_json::json!({"projectPath": root}));
        assert_eq!(reply["result"]["kind"], "ready", "{reply}");
        let layer = LayeredStore::open_reader(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
        assert!(layer.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
        assert_eq!(files(&layer), files(&fresh));
        wire.close();
        serving.join().unwrap();
    });
}
