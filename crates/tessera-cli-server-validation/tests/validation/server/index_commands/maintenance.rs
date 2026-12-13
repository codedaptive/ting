use super::*;

pub(super) fn validation_sync_updates_ancestor_and_uninit_cancels_or_removes_it() {
    let _slot = process_slot(false);
    let p = Project::new();
    #[cfg(unix)]
    let _server = ServerGuard::new(&p);
    let env = [("CCTING_NO_WATCH", "1")];
    let state = p.0.join("state");
    p.init_env(&env);
    let warm = run_env(&p.0, &state, &env, &["sync"]); assert_eq!(warm.0, 0, "{}", warm.1);
    p.source("updated");
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run_env(&child, &state, &env, &["sync"]); assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("Synced 1 changed files"), "{}", r.1);
    assert!(p.names().iter().any(|n| n == "updated"));
    let quiet = run_env(&p.0, &state, &env, &["sync", "--quiet"]); assert_eq!(quiet, (0, String::new()));
    let cancelled = run_env(&p.0, &state, &env, &["uninit"]); assert_eq!(cancelled.0, 0); assert!(cancelled.1.contains("Cancelled"));
    assert!(database_path(&p.0).is_file());
    let removed = run_env(&child, &state, &env, &["uninit", "--force"]);
    assert_eq!(removed.0, 0, "{}", removed.1); assert!(removed.1.contains("Removed Ting from"));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).exists());
    assert_eq!(run_env(&p.0, &state, &env, &["sync", "-q"]), (1, String::new()));
    assert_eq!(run_env(&p.0, &state, &env, &["uninit", "-f"]).0, 0);
}

pub(super) fn validation_a_tableless_sqlite_file_is_repaired_by_init_without_an_already_initialized_message() {
    let _slot = process_slot(false);
    let p = Project::new(); p.source("alpha"); let db = database_path(&p.0);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    rusqlite::Connection::open(&db).unwrap().execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;").unwrap();
    let r = p.run(&["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("without the Ting schema"), "{}", r.1);
    assert!(!r.1.contains("Already initialized"));
    assert!(p.names().iter().any(|n| n == "alpha"));
}

pub(super) fn validation_init_offers_disabled_watch_hooks_on_both_paths_and_uninit_removes_only_its_blocks() {
    let _slot = process_slot(false);
    for already_initialized in [false, true] {
        let p = Project::new(); p.source("alpha");
        assert!(Command::new("git").args(["init", "-q"]).current_dir(&p.0).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").status().unwrap().success());
        let hook = p.0.join(".git/hooks/post-commit");
        std::fs::write(&hook, "#!/bin/sh\n# user hook\necho user\n").unwrap();
        if already_initialized { p.init(); }
        let output = Command::new(env!("CARGO_BIN_EXE_ccting-accept")).args(["init", "--yes"]).current_dir(&p.0)
            .env("CCTING_STATE_DIR", p.0.join("state"))
            .env("CCTING_NO_WATCH", "1")
            .env("CCTING_NO_WATCHDOG", "1").env("CCTING_PPID_POLL_MS", "0").stdin(Stdio::null()).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(output.status.success(), "{text}");
        assert!(text.contains("Installed git post-commit, post-merge, post-checkout hooks"), "{text}");
        assert_eq!(text.contains("Already initialized"), already_initialized);
        let installed = std::fs::read_to_string(&hook).unwrap();
        assert!(installed.contains("# user hook")); assert!(installed.contains(&format!("{UNATTENDED_PROGRAM_NAME} sync")));
        let removed = p.run(&["uninit", "--force"]); assert_eq!(removed.0, 0, "{}", removed.1);
        assert!(removed.1.contains("Removed git post-commit, post-merge, post-checkout sync hooks"));
        let remaining = std::fs::read_to_string(&hook).unwrap();
        assert!(remaining.contains("# user hook")); assert!(!remaining.contains(&format!("{UNATTENDED_PROGRAM_NAME} sync")));
    }
}

pub(super) fn validation_init_help_documents_yes_and_legacy_index() {
    let _slot = process_slot(false);
    let p = Project::new(); let r = p.run(&["init", "--help"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("-y, --yes")); assert!(r.1.contains("-i, --index"));
}
