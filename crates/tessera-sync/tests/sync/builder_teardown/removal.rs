use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_absent_folder_maintenance_removes_record_and_layer", move || {
        guarded(|| {
            let f = Fixture::new("teardown-absent");
            let rec = register_project_over(&f.state, &f.root, &RegisterOptions {
                base: Some(f.main.to_string_lossy().into_owned()),
                kind: Some(ProjectKind::Overlay),
                ..Default::default()
            }, &GitVcs::default()).unwrap();
            let record = record_path(&f.state, &rec.root);
            let layer = layer_path(&f.state, &rec.root);
            assert!(record.is_file() && layer.is_file());
            fs::remove_dir_all(&f.root).unwrap();
            let (mut wire, _, serving) = in_process(&f.state);
            let reply = wire.request("runMaintenance", json!({}));
            assert_eq!(reply["ok"], true, "{reply}");
            let report: MaintenanceReport = serde_json::from_value(reply["result"].clone()).unwrap();
            assert!(report.steps.iter().any(|step| step.step == "maintain-remove-gone" && matches!(step.outcome, StepOutcome::Done(_))));
            assert!(!record.exists());
            assert!(!layer.exists());
            wire.close();
            serving.join().unwrap();
        });
    });

    cases.check("zit_unlisted_directory_is_unregistered", move || {
        guarded(|| {
            let f = Fixture::new("teardown-unlisted");
            let rec = f.register(false, None);
            f.prune();
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
            assert_eq!(report.torn, vec![rec.root]);
            assert!(report.failures.is_empty());
            assert!(registered_project_of(&f.state, &f.root).is_none());
            assert!(f.root.join("app.rs").exists());
        });
    });

    cases.check("zit_matching_seed_is_released_deleted_and_unregistered", move || {
        guarded(|| {
            let f = Fixture::new("teardown-matching");
            let nonce = f.index();
            let rec = f.register(true, Some(nonce));
            f.prune();
            let released = RefCell::new(Vec::new());
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|root| {
                released.borrow_mut().push(root.to_owned());
                Ok(())
            });
            assert_eq!(report.torn, vec![rec.root.clone()]);
            assert_eq!(*released.borrow(), vec![rec.root]);
            assert!(!f.root.join(DEFAULT_INDEX_DIR).exists());
            assert!(f.root.join("app.rs").exists());
            assert!(registered_project_of(&f.state, &f.root).is_none());
        });
    });

    cases.check("zit_unseeded_index_is_left_when_unregistered", move || {
        guarded(|| {
            let f = Fixture::new("teardown-unseeded");
            f.index();
            let rec = f.register(false, None);
            f.prune();
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
            assert_eq!(report.torn, vec![rec.root]);
            assert!(database_path(&f.root).is_file());
            assert!(registered_project_of(&f.state, &f.root).is_none());
        });
    });

    cases.check("zit_different_seed_nonce_leaves_index", move || {
        guarded(|| {
            let f = Fixture::new("teardown-different-nonce");
            let nonce = f.index();
            let rec = f.register(true, Some(format!("other-{nonce}")));
            f.prune();
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
            assert_eq!(report.torn, vec![rec.root]);
            assert!(database_path(&f.root).is_file());
            assert!(registered_project_of(&f.state, &f.root).is_none());
        });
    });
}
