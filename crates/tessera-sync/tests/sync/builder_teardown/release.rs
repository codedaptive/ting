use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_release_failure_keeps_record_and_index", move || {
        guarded(|| {
            let f = Fixture::new("teardown-release-failure");
            let nonce = f.index();
            let rec = f.register(true, Some(nonce));
            f.prune();
            let before = fs::read(record_path(&f.state, &rec.root)).unwrap();
            let error = tear_down_root(&f.state, &GitVcs::default(), &rec, &|_| Err("release failed".into())).unwrap_err();
            assert_eq!(error, format!("could not release {}: release failed", rec.root));
            assert_eq!(fs::read(record_path(&f.state, &rec.root)).unwrap(), before);
            assert!(database_path(&f.root).is_file());
        });
    });

    cases.check("zit_registration_changed_during_release_is_kept", move || {
        guarded(|| {
            let f = Fixture::new("teardown-reregister");
            let nonce = f.index();
            let rec = f.register(true, Some(nonce));
            f.prune();
            let removed = tear_down_root(&f.state, &GitVcs::default(), &rec, &|root| {
                assert_eq!(root, rec.root);
                pin_project(&f.state, &f.root).unwrap();
                Ok(())
            }).unwrap();
            assert!(!removed);
            assert_eq!(registered_project_of(&f.state, &f.root).unwrap().flags, 3);
            assert!(database_path(&f.root).is_file());
        });
    });

    cases.check("zit_worktree_restored_during_release_is_kept", move || {
        guarded(|| {
            let f = Fixture::new("teardown-restored");
            let rec = f.register(false, None);
            git(&f.main, &["worktree", "remove", "--force", "../wt"]);
            fs::create_dir(&f.root).unwrap();
            let removed = tear_down_root(&f.state, &GitVcs::default(), &rec, &|_| {
                fs::remove_dir(&f.root).unwrap();
                git(&f.main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
                Ok(())
            }).unwrap();
            assert!(!removed);
            assert_eq!(registered_project_of(&f.state, &f.root), Some(rec));
            assert!(f.root.join("app.rs").exists());
        });
    });

    cases.check("zit_pinned_gone_is_removed_and_pinned_live_is_unchanged", move || {
        guarded(|| {
            let f = Fixture::new("teardown-pinned");
            f.register(false, None);
            let gone = pin_project(&f.state, &f.root).unwrap();
            let live = register_project(&f.state, &f.main, &RegisterOptions {
                common_dir: Some(f.common.to_string_lossy().into_owned()), ..Default::default()
            }).unwrap();
            pin_project(&f.state, &f.main).unwrap();
            let live_file = record_path(&f.state, &live.root);
            let before = fs::read(&live_file).unwrap();
            f.prune();
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
            assert_eq!(report.torn, vec![gone.root]);
            assert!(registered_project_of(&f.state, &f.root).is_none());
            assert_eq!(fs::read(live_file).unwrap(), before);
        });
    });

    cases.check("zit_maintenance_releases_held_root_with_missing_database", move || {
        guarded(|| {
            let f = Fixture::new("teardown-held");
            f.index();
            let root = f.root.to_string_lossy().into_owned();
            let (mut wire, _, serving) = in_process(&f.state);
            assert_eq!(wire.request("ensure", json!({"projectPath": root}))["result"]["kind"], "ready");
            assert_eq!(wire.request("caughtUp", json!({"root": root}))["ok"], true);
            assert!(read_writer_lock(&f.root, WRITER_LOCK_FILE).is_some());
            fs::remove_file(database_path(&f.root)).unwrap();
            let reply = wire.request("runMaintenance", json!({}));
            assert_eq!(reply["ok"], true, "{reply}");
            let report: MaintenanceReport = serde_json::from_value(reply["result"].clone()).unwrap();
            assert!(report.steps.iter().any(|step| step.step == "maintain-remove-gone" && matches!(step.outcome, StepOutcome::Done(_))));
            assert!(read_writer_lock(&f.root, WRITER_LOCK_FILE).is_none());
            assert!(f.root.join("app.rs").is_file());
            assert!(f.root.join(DEFAULT_INDEX_DIR).is_dir());
            wire.close();
            serving.join().unwrap();
        });
    });
}
