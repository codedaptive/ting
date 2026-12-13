use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_live_worktree_settles_missing_common_dir", move || {
        guarded(|| {
            let f = Fixture::new("teardown-settle");
            let rec = register_project(&f.state, &f.root, &RegisterOptions::default()).unwrap();
            assert_eq!(rec.common_dir, None);
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| panic!("live root released"));
            assert!(report.torn.is_empty());
            assert!(report.failures.is_empty());
            let after = registered_project_of(&f.state, &f.root).unwrap();
            assert_eq!(after.common_dir.as_deref(), f.common.to_str());
            assert_eq!(after.root, rec.root);
            assert_eq!(after.flags, rec.flags);
            assert_eq!(after.seed_nonce, rec.seed_nonce);
            assert_eq!(after.registered_at, rec.registered_at);
        });
    });

    cases.check("zit_indeterminate_root_is_kept_without_release", move || {
        guarded(|| {
            let f = Fixture::new("teardown-indeterminate");
            f.index();
            let rec = register_project(&f.state, &f.root, &RegisterOptions::default()).unwrap();
            f.prune();
            let before = fs::read(record_path(&f.state, &rec.root)).unwrap();
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| panic!("indeterminate root released"));
            assert!(report.torn.is_empty());
            assert!(report.failures.is_empty());
            assert_eq!(fs::read(record_path(&f.state, &rec.root)).unwrap(), before);
            assert!(database_path(&f.root).is_file());
        });
    });

    cases.check("zit_common_dir_that_is_not_a_repository_is_indeterminate", move || {
        guarded(|| {
            let f = Fixture::new("teardown-non-repository-common");
            let nonce = f.index();
            f.prune();
            let not_git = f.main.join("notgit");
            fs::create_dir(&not_git).unwrap();
            let rec = register_project(&f.state, &f.root, &RegisterOptions {
                seeded: true,
                seed_nonce: Some(nonce),
                common_dir: Some(not_git.to_string_lossy().into_owned()),
                ..Default::default()
            }).unwrap();
            let record = record_path(&f.state, &rec.root);
            let before = fs::read(&record).unwrap();
            assert_eq!(judge_root(&GitVcs::default(), &rec), TeardownVerdict::Indeterminate);
            let released = RefCell::new(Vec::new());
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|root| {
                released.borrow_mut().push(root.to_owned());
                Ok(())
            });
            assert!(report.torn.is_empty());
            assert!(report.failures.is_empty());
            assert!(released.borrow().is_empty());
            assert_eq!(fs::read(record).unwrap(), before);
            assert!(database_path(&f.root).is_file());
        });
    });

    #[cfg(unix)]
    cases.check("zit_dangling_git_link_root_is_indeterminate_and_kept", move || {
        guarded(|| {
            let f = Fixture::new("teardown-dangling-link");
            let root = f.root.join("pinned");
            fs::create_dir(&root).unwrap();
            std::os::unix::fs::symlink(root.join("missing"), root.join(".git")).unwrap();
            register_project(&f.state, &root, &RegisterOptions::default()).unwrap();
            let rec = pin_project(&f.state, &root).unwrap();
            let record = record_path(&f.state, &rec.root);
            let before = fs::read(&record).unwrap();
            assert_eq!(judge_root(&GitVcs::default(), &rec), TeardownVerdict::Indeterminate);
            let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| panic!("indeterminate root released"));
            assert!(report.torn.is_empty());
            assert!(report.failures.is_empty());
            assert_eq!(fs::read(record).unwrap(), before);
            assert_eq!(registered_project_of(&f.state, &root), Some(rec));
        });
    });

    #[cfg(unix)]
    cases.check("zit_same_directory_via_symlink_is_live", move || {
        guarded(|| {
            let f = Fixture::new("teardown-identity");
            let mut rec = f.register(false, None);
            let alias = f.tree.root.join("alias");
            std::os::unix::fs::symlink(&f.root, &alias).unwrap();
            rec.root = alias.to_string_lossy().into_owned();
            assert_eq!(judge_root(&GitVcs::default(), &rec), TeardownVerdict::Live { common_dir: None });
            assert!(registered_project_of(&f.state, &f.root).is_some());
        });
    });
}
