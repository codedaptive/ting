use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_seed_worktree_seeded_over_wire", move || {
        let (tree, source, target) = worktrees("seed-wire");
        index(&source);
        let state = tree.root.join("state");
        let (mut wire, jobs, serving) = in_process(&state);
        let root = target.to_str().unwrap();
        let reply = wire.request("seedWorktree", json!({ "projectPath": root }));
        assert_eq!(reply["ok"], true);
        assert_eq!(reply["result"], json!({ "kind": "seeded", "root": root }));
        assert!(is_initialized(&target));
        let record = registered_project_of(&state, &target).unwrap();
        assert_eq!(record.root, root);
        assert_ne!(record.flags & PROJECT_FLAG_SEEDED, 0);
        assert!(jobs.ended_ok("seed", root));
        assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
        // The held root queues a catch-up; stop gives a running job its grace to finish, then leaves it held.
        assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
        wire.close();
        serving.join().unwrap();
    });
}

pub(super) fn ineligible(cases: &mut crate::Cases) {
    cases.check("zit_seed_worktree_already_indexed", move || {
        let (tree, _source, target) = worktrees("seed-already-indexed");
        index(&target);
        let (send, _messages) = mpsc::channel();
        let jobs = Arc::new(JobLines::default());
        let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
        assert_eq!(service.seed_worktree(&target), SeedOutcome::AlreadyIndexed {
            root: target.to_str().unwrap().to_owned(),
        });
        assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ")));
        service.stop(Duration::from_secs(60));
    });

    cases.check("zit_seed_worktree_no_indexed_sibling", move || {
        let (tree, _source, target) = worktrees("seed-no-sibling");
        let (send, _messages) = mpsc::channel();
        let jobs = Arc::new(JobLines::default());
        let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
        assert_eq!(service.seed_worktree(&target), SeedOutcome::NoSibling);
        assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
        assert!(!is_initialized(&target));
        service.stop(Duration::from_secs(60));
    });
}

pub(super) fn failure(cases: &mut crate::Cases) {
    cases.check("zit_seed_worktree_failed_over_wire", move || {
        let (tree, source, target) = worktrees("seed-failed");
        index(&source);
        std::fs::create_dir(index_dir(&target)).unwrap();
        let mut wal = database_path(&target).into_os_string();
        wal.push("-wal");
        let wal = PathBuf::from(wal);
        std::fs::create_dir(&wal).unwrap();
        assert!(is_initialized(&source));
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let reply = wire.request("seedWorktree", json!({ "projectPath": target.to_str().unwrap() }));
        assert_eq!(reply["ok"], true);
        assert_eq!(reply["result"]["kind"], "failed");
        assert!(reply["result"]["message"].as_str().is_some_and(|message| !message.is_empty()));
        assert!(jobs.all().iter().any(|line| line.contains(" job start seed ")));
        assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
        assert!(!is_initialized(&target));
        assert!(wal.is_dir());
        wire.close();
        serving.join().unwrap();
    });
}
