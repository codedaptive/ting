use super::*;

pub(super) fn current_over_unsettled(name: &str, incomplete: bool) -> Fixture {
    let f = Fixture::with_index(name, true, incomplete);
    let vcs = GitVcs::default();
    let layer = LayeredStore::create(&database_path(&f.worktree), f.base_reader()).unwrap();
    let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
        &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success);
    drop(handle);
    if incomplete {
        let revision = f.base.content_revision().unwrap();
        f.base.begin_index_job(2_000).unwrap();
        assert_eq!(f.base.content_revision().unwrap(), revision);
    }
    f
}

pub(super) fn unsettled_base_cases(cases: &mut crate::Cases) {
    for (name, incomplete, completion) in [
        ("incomplete_base", true, ::graph_data::IndexCompletion::Incomplete),
        ("unrecorded_base", false, ::graph_data::IndexCompletion::Unrecorded),
    ] {
        cases.check(&format!("{name}/currency_uses_the_layer_completion"), move || {
            let f = current_over_unsettled(name, incomplete);
            let layer = LayeredStore::open_reader(&database_path(&f.worktree), f.base_reader()).unwrap();
            assert_eq!(layer.own_completion().unwrap(), ::graph_data::IndexCompletion::Complete);
            assert_eq!(layer.completion().unwrap(), completion);
            assert_eq!(::index_overlay::overlay_currency_of(&layer).unwrap(), OverlayCurrency::Current);
        });
        cases.check(&format!("{name}/read_layer_currency_uses_the_layer_completion"), move || {
            let f = current_over_unsettled(name, incomplete);
            assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Current));
        });
        cases.check(&format!("{name}/catch_up_keeps_a_current_layer"), move || {
            let f = current_over_unsettled(name, incomplete);
            let path = database_path(&f.worktree);
            let before = std::fs::read(&path).unwrap();
            let vcs = GitVcs::default();
            let answer = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
                false, &options(&vcs), &mut |_| {}, None);
            assert!(answer.is_ok());
            let (handle, sync) = answer.unwrap();
            assert!(sync.is_none());
            drop(handle);
            assert_eq!(std::fs::read(&path).unwrap(), before);
        });
        cases.check(&format!("{name}/sync_paths_uses_the_layer_completion"), move || {
            let f = current_over_unsettled(name, incomplete);
            let handle = LayeredStore::open(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
            let count = handle.write_count().unwrap();
            write(&f.worktree, "edit.rs", "pub fn newly_edited() {}\n");
            let changes = ::watcher_bursts::ChangeSet { changed: vec!["edit.rs".into()], ..Default::default() };
            let vcs = GitVcs::default();
            let result = ::index_engine::sync_paths(&f.worktree, &handle, &changes, &options(&vcs),
                None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
            assert!(result.success);
            assert_eq!(result.files_checked, 1);
            assert_eq!(handle.write_count().unwrap(), count + 1);
            assert_eq!(handle.own_completion().unwrap(), ::graph_data::IndexCompletion::Complete);
            assert_eq!(handle.completion().unwrap(), completion);
            // Rule 52: a sync that writes no row sets no mark and raises no count; it may still move `revision`.
            let before = (handle.content_revision().unwrap(), handle.write_count().unwrap());
            let result = ::index_engine::sync_paths(&f.worktree, &handle, &Default::default(), &options(&vcs),
                None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
            assert!(result.success);
            assert_eq!(result.files_checked, 0);
            assert_eq!(handle.own_completion().unwrap(), ::graph_data::IndexCompletion::Complete);
            assert_eq!((handle.content_revision().unwrap(), handle.write_count().unwrap()), before);
        });
    }
}
