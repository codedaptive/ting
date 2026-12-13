use super::*;

#[cfg(unix)]
pub(super) struct ServerGuard {
    state: PathBuf,
    created: std::time::SystemTime,
}

#[cfg(unix)]
impl ServerGuard {
    pub(super) fn new(p: &Project) -> Self {
        Self { state: p.0.join("state"), created: std::time::SystemTime::now() }
    }
}

#[cfg(unix)]
impl Drop for ServerGuard {
    fn drop(&mut self) {
        crate::server::stop_servers::stop_servers_of(&self.state, self.created);
    }
}

#[cfg(unix)]
pub(super) fn validation_recovery_cli_sync_prints_the_summary_of_an_edit() {
    let _slot = process_slot(false);
    let p = Project::new();
    let server = ServerGuard::new(&p);
    let env = [("CCTING_NO_WATCH", "1")];
    p.init_env(&env);
    let warm = run_output(&p.0, &server.state, &env, &["sync"]);
    assert_eq!(warm.status.code(), Some(0), "{}", String::from_utf8_lossy(&warm.stderr));
    p.source("updated");
    let r = run_output(&p.0, &server.state, &env, &["sync"]);
    assert_eq!(r.status.code(), Some(0), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(String::from_utf8_lossy(&r.stdout).contains("Synced 1 changed files"), "{}", String::from_utf8_lossy(&r.stdout));
    assert!(server.state.join("server.pid").is_file());
    assert!(p.names().iter().any(|n| n == "updated"));
}

#[cfg(unix)]
pub(super) fn validation_recovery_cli_sync_refuses_a_live_foreign_writer_through_a_started_server() {
    let _slot = process_slot(false);
    let p = Project::new();
    let server = ServerGuard::new(&p);
    p.init();
    let writer = p.0.join(DEFAULT_INDEX_DIR).join("writer.pid");
    let record = "{\"pid\":1,\"mode\":\"builder\",\"startedAt\":1}\n";
    std::fs::write(&writer, record).unwrap();
    let r = run_output(&p.0, &server.state, &[], &["sync"]);
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("Failed to sync:"), "{stderr}");
    assert!(stderr.contains("writer lock held by PID 1"), "{stderr}");
    assert!(server.state.join("server.pid").is_file());
    assert_eq!(std::fs::read_to_string(&writer).unwrap(), record);
}

fn resolution_failing_project() -> Project {
    let p = Project::new();
    std::fs::write(p.0.join("a.py"), "def helper():\n    return 1\n\ndef run():\n    return helper()\n").unwrap();
    let r = run_env(&p.0, &p.0.join("state"), &[("CCTING_NO_WATCH", "1")], &["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    p
}

/// After init and a warm-up sync, refuse call-edge inserts and change a.py so the next sync has a call to resolve.
fn fail_next_resolution(p: &Project) {
    let db = database_path(&p.0);
    let kinds = Store::open_reader(&db).unwrap().edge_kind_counts().unwrap();
    assert!(kinds.iter().any(|(kind, n)| kind.as_str() == "calls" && *n > 0), "{kinds:?}");
    // Only resolution writes call edges, so refusing them fails the sync's resolution step and nothing else.
    rusqlite::Connection::open(&db).unwrap().execute_batch(
        "CREATE TRIGGER refuse_call_edges BEFORE INSERT ON edges WHEN NEW.kind = 'calls' \
         BEGIN SELECT RAISE(ABORT, 'refused by the fixture'); END;").unwrap();
    std::fs::write(p.0.join("a.py"), "def helper():\n    return 2\n\ndef run():\n    return helper()\n").unwrap();
}

#[cfg(unix)]
pub(super) fn resolution_failure() {
    let rows: &[(&str, &[&str])] = &[
        ("sync", &["sync"]),
        ("sync --quiet", &["sync", "--quiet"]),
    ];
    crate::cases::table(rows, |_, args| {
        let _slot = process_slot(false);
        let p = resolution_failing_project();
        let server = ServerGuard::new(&p);
        let env = [("CCTING_NO_WATCH", "1")];
        let warm = run_output(&p.0, &server.state, &env, &["sync"]);
        assert_eq!(warm.status.code(), Some(0), "{}", String::from_utf8_lossy(&warm.stderr));
        fail_next_resolution(&p);
        let r = run_output(&p.0, &server.state, &env, args);
        let stderr = String::from_utf8_lossy(&r.stderr);
        assert_eq!(r.status.code(), Some(1), "{stderr}");
        if args.contains(&"--quiet") {
            assert!(r.stdout.is_empty(), "{}", String::from_utf8_lossy(&r.stdout));
            assert!(r.stderr.is_empty(), "{stderr}");
        } else {
            assert!(stderr.contains("Failed to sync:"), "{stderr}");
            assert!(stderr.contains("refused by the fixture"), "{stderr}");
            assert!(!stderr.contains("does not hold"), "{stderr}");
        }
        assert!(server.state.join("server.pid").is_file());
    });
}

#[cfg(unix)]
pub(super) fn validation_recovery_cli_sync_refuses_a_live_writer_in_the_owner_data_directory() {
    let _slot = process_slot(false);
    let p = Project::new(); p.source("alpha");
    let server = ServerGuard::new(&p);
    let custom = [("CCTING_DIR", ".custom")];
    let r = run_env(&p.0, &server.state, &custom, &["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    let writer = p.0.join(".custom").join("writer.pid");
    let record = "{\"pid\":1,\"mode\":\"builder\",\"startedAt\":1}\n";
    std::fs::write(&writer, record).unwrap();
    let r = run_output(&p.0, &server.state, &custom, &["sync"]);
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("Failed to sync:"), "{stderr}");
    assert!(stderr.contains("writer lock held by PID 1"), "{stderr}");
    assert!(stderr.contains(&writer.display().to_string()), "{stderr}");
    assert!(server.state.join("server.pid").is_file());
    assert_eq!(std::fs::read_to_string(&writer).unwrap(), record);
}
