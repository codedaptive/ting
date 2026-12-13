//! The same restricted CLI must also let the builder maintain the index.
use super::*;

pub(super) fn check(server: &Server, fixture: &Repo, root: &Path, profile: &str, root2: &Path, profile2: &str) {
    let env = [("CCTING_ASCII", "1"), ("NO_COLOR", "1")];
    let sync = sandboxed(server, root, profile, &["sync"], &env, None);
    let stdout = String::from_utf8_lossy(&sync.stdout);
    assert_eq!(sync.status.code(), Some(0), "sync: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&sync.stderr));
    assert!(stdout.contains("[i] Already up to date\nDone\n"), "sync: {stdout}");

    let init = sandboxed(server, root2, profile2, &["init", "-y", root2.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&init.stdout);
    assert_eq!(init.status.code(), Some(0), "init: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&init.stderr));
    assert!(stdout.contains("Initialized in"), "init: {stdout}");
    let after_init = stdout.split_once("Initialized in").unwrap().1;
    // The rail line before the phase lines is not pinned: only the phase lines and their order are.
    let after_parsing = after_init.split_once("\nScanning files...\nParsing code...\n")
        .unwrap_or_else(|| panic!("init: missing scanning and parsing phase lines: {stdout}")).1;
    let after_linking = after_parsing.split_once("Resolving refs...\nLinking dynamic dispatch...\n")
        .unwrap_or_else(|| panic!("init: missing resolving and linking phase lines: {stdout}")).1;
    let after_summary = after_linking.split_once("Indexed ")
        .unwrap_or_else(|| panic!("init: missing summary after phases: {stdout}")).1;
    assert!(after_summary.contains("Done"), "init: missing outro after summary: {stdout}");
    assert!(root2.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME).is_file());

    let init_again = sandboxed(server, root2, profile2, &["init", "-y", root2.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&init_again.stdout);
    assert_eq!(init_again.status.code(), Some(0), "init again: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&init_again.stderr));
    assert!(stdout.contains("Already initialized in"), "init again: {stdout}");
    assert!(stdout.contains("index\" to re-index"), "init again: {stdout}");
    assert!(!stdout.contains(&format!("Initialized in {}", root2.display())), "init again: {stdout}");

    let index = sandboxed(server, root, profile, &["index", "--verbose"], &env, None);
    let stdout = String::from_utf8_lossy(&index.stdout);
    assert_eq!(index.status.code(), Some(0), "index: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&index.stderr));
    assert!(stdout.contains("Indexing project"), "index: {stdout}");
    let after_heading = stdout.split_once("Indexing project").unwrap().1;
    let phases = regex::Regex::new(r"(?m)^\[\d+\.\ds\] Phase: (scanning|parsing)$").unwrap();
    let phases: Vec<_> = phases.captures_iter(after_heading).map(|caps| caps[1].to_owned()).collect();
    assert!(phases.starts_with(&["scanning".to_owned(), "parsing".to_owned()]), "index phases: {stdout}");
    let files_found = regex::Regex::new(r"(?m)^\[\d+\.\ds\]   1 files found$").unwrap();
    assert!(files_found.is_match(after_heading), "index files found: {stdout}");
    let counted = regex::Regex::new(r"(?m)^\[\d+\.\ds\]   \d+/\d+ \(\d+%\)(?: - .+)?$").unwrap();
    assert!(counted.is_match(after_heading), "index counted progress: {stdout}");
    assert_eq!(stdout.lines().last(), Some("Done"), "index: {stdout}");

    let quiet = sandboxed(server, root, profile, &["index", "--quiet", "--verbose"], &env, None);
    assert_eq!(quiet.status.code(), Some(0), "quiet index: stdout: {}; stderr: {}", String::from_utf8_lossy(&quiet.stdout), String::from_utf8_lossy(&quiet.stderr));
    assert!(quiet.stdout.is_empty(), "quiet index: {}", String::from_utf8_lossy(&quiet.stdout));

    let empty = fixture.dir.join("empty");
    std::fs::create_dir(&empty).unwrap();
    for (args, token) in [(&["status"][..], "Not initialized"), (&["status", "-j"][..], "\"initialized\":false")] {
        let output = server.command(&empty).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains(token), "{args:?}: {stdout}");
        if args.len() == 1 {
            assert!(stdout.contains(empty.to_str().unwrap()), "{args:?}: {stdout}");
        }
    }

    let db = root2.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME);
    let lock = root2.join(DEFAULT_INDEX_DIR).join("writer.pid");
    let acquired = ::host_lock::writer::try_acquire_writer_lock_at_path_in(root2, &lock, "builder", None, || {
        ::host_lock::writer::read_index_identity_at_database(&db)
    }).unwrap();
    assert!(matches!(acquired, ::host_lock::writer::WriterAcquire::Acquired { .. }), "{acquired:?}");
    let refused = sandboxed(server, root2, profile2, &["uninit", "--force"], &env, None);
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert_eq!(refused.status.code(), Some(1), "uninit with writer: {stderr}");
    assert!(stderr.contains("Failed to uninitialize:"), "{stderr}");
    assert!(stderr.contains(&format!("writer lock held by PID {}", std::process::id())), "{stderr}");
    assert!(db.is_file(), "uninit removed the database while the writer held its lock");
    ::host_lock::writer::release_writer_lock_at_path(&lock);

    let uninit = sandboxed(server, root2, profile2, &["uninit", "--force"], &env, None);
    let stdout = String::from_utf8_lossy(&uninit.stdout);
    assert_eq!(uninit.status.code(), Some(0), "uninit: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&uninit.stderr));
    assert!(stdout.contains("Removed Ting from"), "uninit: {stdout}");
    assert!(!root2.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME).exists());

    let verbose_init = sandboxed(server, root2, profile2, &["init", "-y", "--verbose", root2.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&verbose_init.stdout);
    assert_eq!(verbose_init.status.code(), Some(0), "verbose init: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&verbose_init.stderr));
    assert!(stdout.contains("Initialized in"), "verbose init: {stdout}");
    let scanning = regex::Regex::new(r"(?m)^\[\d+\.\ds\] Phase: scanning$").unwrap();
    assert!(scanning.is_match(stdout.split_once("Initialized in").unwrap().1), "verbose init scanning: {stdout}");
    assert!(!stdout.lines().any(|line| line == "Scanning files..."), "verbose init: {stdout}");

    let schemaless_fixture = Repo::new("no-cli-index-open-schemaless");
    let root3 = schemaless_fixture.repo();
    std::fs::create_dir(root3.join(DEFAULT_INDEX_DIR)).unwrap();
    std::fs::write(root3.join(DEFAULT_INDEX_DIR).join(".gitignore"), "*\n").unwrap();
    std::fs::write(root3.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME), "").unwrap();
    let rebuilt = sandboxed(server, &root3, &super::profile(&root3), &["init", "-y", root3.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&rebuilt.stdout);
    assert_eq!(rebuilt.status.code(), Some(0), "schemaless init: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&rebuilt.stderr));
    assert!(stdout.contains("without the Ting schema"), "schemaless init: {stdout}");
    assert!(stdout.contains("Initialized in"), "schemaless init: {stdout}");
}
