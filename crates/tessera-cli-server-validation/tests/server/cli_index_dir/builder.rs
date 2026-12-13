use super::*;

pub(super) fn cli_builder_folder_case(operation: &str) {
    let _slot = process_slot(false);
    assert!(std::env::var_os("CCTING_DIR").is_none());
    let temp = TempDir::new("cli-folder-builder");
    let root = init_repo(&temp.path.join("repo"));
    std::fs::write(root.join(".gitignore"), ".custom/\n").unwrap();
    build(&root);
    std::fs::rename(root.join(DEFAULT_INDEX_DIR), root.join(".custom")).unwrap();
    let fixture = Fixture { temp, root, locks: Vec::new() };
    let server = fixture.start();

    if operation != "ensure" && operation != "tool_ensure" {
        std::fs::write(fixture.root.join("src/app/main.ts"), "export function changedB1b() { return 42; }\n").unwrap();
    }
    if operation == "sync" {
        let output = server.command(&fixture.root).env("CCTING_DIR", ".custom").arg("sync").output().unwrap();
        assert_eq!(output.status.code(), Some(0), "sync must succeed in the CLI folder: {}", String::from_utf8_lossy(&output.stderr));
    } else if !operation.starts_with("tool_") {
        cli(&server, &fixture.root, &["status", "-j"]);
    }

    if operation == "ensure" || operation == "tool_ensure" {
        if operation == "tool_ensure" {
            cli(&server, &fixture.root, &["explore", "x"]);
        }
        // The builder's open job takes the lock (`crates/builder/src/builder/open_job.rs`); the hold the command asked
        // for waits for that open only up to its open wait, so the lock may come after the answer. This polls for the
        // lock itself and fails past `HANG_GUARD`.
        let lock = fixture.root.join(".custom").join(WRITER_LOCK_FILE);
        let deadline = Instant::now() + HANG_GUARD;
        while !lock.exists() {
            assert!(Instant::now() < deadline, "{operation}: no builder took {} within {HANG_GUARD:?}", lock.display());
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(!fixture.root.join(DEFAULT_INDEX_DIR).exists(), "the default folder must remain untouched");
    } else {
        // The first command in `.custom` has the builder hold the root, and the hold's open queues a catch-up sync
        // (`crates/builder/src/builder/open_job.rs`) that a worker runs, in no order against the hold's
        // answer; explore catches up by itself only when its answer uses a stale file or the folder's revision moved,
        // and this case moves none. So the answer is read again until it names the changed symbol's file, failing past
        // `HANG_GUARD` with the last answer. `status -j`'s completeness cannot stand in for that answer: a sync that
        // writes no row to a complete index sets no incomplete mark, and one that writes sets it only in its first
        // write (server spec rules 52 and 56), so a status read before then looks caught up.
        let mut answer = cli(&server, &fixture.root, &["explore", "changedB1b"]);
        let deadline = Instant::now() + HANG_GUARD;
        while !answer.contains("src/app/main.ts") && (operation == "first_open_sync" || operation == "tool_fresh_sync") {
            assert!(Instant::now() < deadline, "{operation}: explore did not name src/app/main.ts within {HANG_GUARD:?}; last answer: {answer}");
            std::thread::sleep(Duration::from_millis(50));
            answer = cli(&server, &fixture.root, &["explore", "changedB1b"]);
        }
        assert!(!fixture.root.join(DEFAULT_INDEX_DIR).exists(), "the default folder must remain untouched");
        assert!(answer.contains("src/app/main.ts"), "{operation} must index the changed symbol in the CLI folder: {answer}");
    }
}

pub(super) fn zit_cli_folder_b1b_seed() {
    let _slot = process_slot(false);
    assert!(std::env::var_os("CCTING_DIR").is_none());
    let temp = TempDir::new("cli-folder-seed");
    let root = init_repo(&temp.path.join("repo"));
    std::fs::write(root.join(".gitignore"), ".custom/\n").unwrap();
    build(&root);
    std::fs::rename(root.join(DEFAULT_INDEX_DIR), root.join(".custom")).unwrap();
    git(&root, &["worktree", "add", "-q", "--detach", "../target"]);
    let target = temp.path.join("target");
    assert!(!target.join(".custom").exists());
    assert!(!target.join(DEFAULT_INDEX_DIR).exists());
    let fixture = Fixture { temp, root, locks: Vec::new() };
    let server = fixture.start();
    let output = server.command(&fixture.root).env("CCTING_DIR", ".custom")
        .args(["project", "seed", target.to_str().unwrap()]).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "stdout: {stdout}; stderr: {stderr}");
    assert!(stdout.contains(&format!("Seeded {}", target.display())), "{stdout}");
    assert!(target.join(".custom").join(database_path(&target).file_name().unwrap()).is_file());
    assert!(!target.join(DEFAULT_INDEX_DIR).exists());
}

pub(super) fn zit_cli_folder_b1b_quiet_sync_no_daemon_notice() {
    let _slot = process_slot(false);
    assert!(std::env::var_os("CCTING_DIR").is_none());
    let temp = TempDir::new("cli-folder-quiet-sync");
    let root = init_repo(&temp.path.join("repo"));
    build(&root);
    let fixture = Fixture { temp, root, locks: Vec::new() };
    let server = fixture.start();
    let output = server.command(&fixture.root).env_remove("CCTING_DIR").env("CCTING_NO_DAEMON", "1")
        .args(["sync", "--quiet"]).output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "quiet sync must succeed: {stderr}");
    let lines: Vec<_> = stderr.lines().collect();
    assert_eq!(lines.len(), 1, "quiet sync must print exactly one notice line: {stderr:?}");
    assert!(lines[0].contains("CCTING_NO_DAEMON"), "{stderr}");
}
