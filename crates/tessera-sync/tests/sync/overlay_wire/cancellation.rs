use super::*;

pub(super) fn cancelled_catch_up_cases(cases: &mut crate::Cases) {
    for (name, kind) in [
        ("cancel_stale", "stale"),
        ("cancel_refresh", "refresh"),
        ("cancel_scope", "scope"),
        ("cancel_missing", "missing"),
        ("cancel_marked", "marked"),
    ] {
        cases.check(name, move || {
            let f = Fixture::new(name, true);
            f.change_worktree();
            let path = database_path(&f.worktree);
            let vcs = GitVcs::default();
            match kind {
                "missing" => assert!(!path.exists()),
                "marked" => f.interrupted(),
                _ => {
                    let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
                    let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs,
                        &f.worktree, &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
                    assert!(result.success);
                    match kind {
                        "stale" => handle.set_metadata(INDEXED_AT_COMMIT_KEY, "", 1_000).unwrap(),
                        "scope" => handle.set_metadata(LAYER_SCOPE_DIGEST_KEY, "", 1_000).unwrap(),
                        _ => {}
                    }
                }
            }
            if kind != "missing" {
                let layer = LayeredStore::open_reader(&path, f.base_reader()).unwrap();
                let expected = match kind {
                    "stale" => OverlayCurrency::Stale,
                    "marked" => OverlayCurrency::Marked,
                    _ => OverlayCurrency::Current,
                };
                assert_eq!(::index_overlay::overlay_currency_of(&layer).unwrap(), expected);
                if kind == "scope" {
                    assert_eq!(layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).unwrap().as_deref(), Some(""));
                }
                if kind == "refresh" {
                    assert!(!layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).unwrap().unwrap_or_default().is_empty());
                }
            }
            let cancel = AtomicBool::new(false);
            let mut progress = |p: &IndexProgress| {
                if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
                    cancel.store(true, Ordering::SeqCst);
                }
            };
            let (handle, result) = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
                kind == "refresh", &options(&vcs), &mut progress, Some(&cancel)).unwrap();
            assert!(result.unwrap().cancelled);
            assert!(cancel.load(Ordering::SeqCst));
            assert_eq!(handle.own_completion().unwrap(), ::store_types::IndexCompletion::Incomplete);
            assert_eq!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
            drop(handle);
            let (handle, result) = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
                false, &options(&vcs), &mut |_| {}, None).unwrap();
            assert!(result.unwrap().success);
            assert_eq!(handle.own_completion().unwrap(), ::store_types::IndexCompletion::Complete);
            assert!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
        });
    }
}
