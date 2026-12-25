// codechi:test rit
//! Pinned fork init/index path, schema-less repair, and maintenance command contracts.

use crate::process_slot::process_slot;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use ::shared::PROGRAM_NAME;
use ::shared::UNATTENDED_PROGRAM_NAME;
use ::store::location::{database_path, DATABASE_FILENAME, DEFAULT_INDEX_DIR, SEARCH_INDEX_FILENAME};
use ::store::Store;

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Project(PathBuf);
impl Project {
    fn new() -> Self {
        let raw = std::env::temp_dir().join(format!("ccting-cli-index-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&raw).unwrap();
        Self(std::fs::canonicalize(raw).unwrap())
    }
    fn source(&self, name: &str) { std::fs::write(self.0.join("a.py"), format!("def {name}():\n    return 1\n")).unwrap(); }
    fn run(&self, args: &[&str]) -> (i32, String) { run(&self.0, &self.0.join("state"), args) }
    fn init(&self) { self.init_env(&[]); }
    fn init_env(&self, env: &[(&str, &str)]) {
        self.source("alpha"); let r = run_env(&self.0, &self.0.join("state"), env, &["init", "--yes"]);
        assert_eq!(r.0, 0, "{}", r.1);
        assert!(r.1.contains("Initialized in"), "{}", r.1);
    }
    fn names(&self) -> Vec<String> { names_at(&database_path(&self.0)) }
}
impl Drop for Project { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
/// The `a.py` names the store at `db` holds, read from that exact file.
fn names_at(db: &Path) -> Vec<String> {
    let store = Store::open_reader(db).unwrap();
    let names = store.nodes_by_file("a.py").unwrap().into_iter().map(|n| n.name).collect();
    store.close().unwrap(); names
}
fn run(cwd: &Path, state: &Path, args: &[&str]) -> (i32, String) {
    run_env(cwd, state, &[], args)
}
fn run_env(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> (i32, String) {
    let r = run_output(cwd, state, env, args);
    (r.status.code().unwrap_or(-1), format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr)))
}
fn run_output(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ccting")).args(args).current_dir(cwd)
        .stdin(Stdio::null()).env("CCTING_STATE_DIR", state).env_remove("CCTING_NO_DAEMON")
        .env("CCTING_NO_WATCHDOG", "1").env("CCTING_PPID_POLL_MS", "0")
        .env("CCTING_NO_WATCH", "0").env("NO_COLOR", "1")
        .env_remove("CCTING_DIR")
        .envs(env.iter().copied()).output().unwrap()
}

fn run_with_yes(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> (i32, String) {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_ccting")).args(args).current_dir(cwd)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .env("CCTING_STATE_DIR", state).env_remove("CCTING_NO_DAEMON")
        .env("CCTING_NO_WATCHDOG", "1").env("CCTING_PPID_POLL_MS", "0")
        .env("CCTING_NO_WATCH", "0").env("NO_COLOR", "1")
        .env_remove("CCTING_DIR").envs(env.iter().copied()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"y\n").unwrap();
    let r = child.wait_with_output().unwrap();
    (r.status.code().unwrap_or(-1), format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr)))
}

fn color_output(p: &Project, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ccting")).args(args).current_dir(&p.0)
        .stdin(Stdio::null()).env("CCTING_STATE_DIR", p.0.join("state"))
        .env_remove("CCTING_NO_DAEMON").env("CCTING_UNICODE", "1").env_remove("CCTING_ASCII")
        .env_remove("CCTING_DIR").env_remove("CI").env_remove("FORCE_COLOR").env_remove("NO_COLOR")
        .output().unwrap()
}

#[test]
fn validation_ansi_uninit_warning_and_no_color_override() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["--no-color", "uninit"]);
    assert!(plain.status.success());
    assert_eq!(String::from_utf8(plain.stdout).unwrap(), format!("⚠ Ting is not initialized in {}\n", p.0.display()));
    let colored = color_output(&p, &["--color", "uninit"]);
    assert!(colored.status.success());
    assert_eq!(String::from_utf8(colored.stdout).unwrap(), format!("\x1b[33m⚠\x1b[0m Ting is not initialized in {}\n", p.0.display()));
}

#[test]
fn validation_ansi_index_error_and_default_pipe() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["index"]);
    assert_eq!(plain.status.code(), Some(1));
    assert_eq!(String::from_utf8(plain.stderr).unwrap(), format!("✗ Ting not initialized in {}\n", p.0.display()));
    let colored = color_output(&p, &["--color", "index"]);
    assert_eq!(colored.status.code(), Some(1));
    assert_eq!(String::from_utf8(colored.stderr).unwrap(), format!("\x1b[31m✗\x1b[0m Ting not initialized in {}\n", p.0.display()));
}

#[test]
fn validation_ansi_daemon_info_and_no_color_override() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["--no-color", "daemon"]);
    assert!(plain.status.success());
    assert_eq!(String::from_utf8(plain.stdout).unwrap(), "ℹ No Ting server running.\n");
    let colored = color_output(&p, &["--color", "daemon"]);
    assert!(colored.status.success());
    assert_eq!(String::from_utf8(colored.stdout).unwrap(), "\x1b[34mℹ\x1b[0m No Ting server running.\n");
}

#[test]
fn validation_init_with_closed_stdin_builds_by_default_and_legacy_index_is_ignored() {
    let _slot = process_slot(false);
    for flags in [vec!["init", "--yes"], vec!["init", "-yi"]] {
        let p = Project::new(); p.source("alpha");
        let r = p.run(&flags); assert_eq!(r.0, 0, "{}", r.1);
        assert!(r.1.contains("Initialized in"), "{}", r.1);
        assert!(p.names().iter().any(|n| n == "alpha"));
        let again = p.run(&["init", "--yes"]); assert_eq!(again.0, 0);
        assert!(again.1.contains("Already initialized"));
        assert!(again.1.contains(&format!("\"{PROGRAM_NAME} index\"")));
    }
}

#[test]
fn validation_explicit_uninitialized_index_path_never_rebuilds_its_initialized_parent() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init();
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let db = database_path(&p.0); let before = std::fs::metadata(&db).unwrap().modified().unwrap();
    let r = p.run(&["index", child.to_str().unwrap(), "--quiet"]);
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(r.1.contains(&format!("not initialized in {}", child.display())), "{}", r.1);
    assert!(r.1.contains(p.0.to_str().unwrap()));
    assert_eq!(std::fs::metadata(db).unwrap().modified().unwrap(), before);
    assert!(!child.join(DEFAULT_INDEX_DIR).exists());
}

#[test]
fn validation_explicit_initialized_and_bare_index_rebuild_the_selected_project() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init(); p.source("replacement");
    let r = p.run(&["index", p.0.to_str().unwrap(), "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(p.names().iter().any(|n| n == "replacement"));
    assert!(!p.names().iter().any(|n| n == "alpha"));
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run(&child, &p.0.join("state"), &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).join("rebuild.pid").exists());
    assert!(!p.0.join(DEFAULT_INDEX_DIR).join("writer.pid").exists());
}

#[test]
fn validation_schema_less_ancestor_never_hijacks_cli_guidance_and_init_repairs_empty_file() {
    let _slot = process_slot(false);
    let p = Project::new(); p.source("alpha");
    let db = database_path(&p.0); std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, b"").unwrap();
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run(&child, &p.0.join("state"), &["index"]);
    assert_eq!(r.0, 1); assert!(r.1.contains(&format!("not initialized in {}", child.display())), "{}", r.1);
    assert!(r.1.contains(&format!("{PROGRAM_NAME} init")));
    assert!(!r.1.contains("no such table"));
    let r = p.run(&["init", "--yes"]); assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("without the Ting schema"), "{}", r.1);
    assert!(!r.1.contains("Already initialized"));
    assert!(p.names().iter().any(|n| n == "alpha"));
}

#[test]
fn validation_init_refuses_foreign_file_without_modifying_it_and_refuses_filesystem_root() {
    let _slot = process_slot(false);
    let p = Project::new(); let db = database_path(&p.0);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap(); std::fs::write(&db, b"hello").unwrap();
    let r = p.run(&["init", "--yes"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("is not a SQLite database"), "{}", r.1);
    assert_eq!(std::fs::read(db).unwrap(), b"hello");
    let r = p.run(&["init", "/", "--yes"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("Refusing to initialize"), "{}", r.1);
    let r = p.run(&["index", "/", "--quiet"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("the filesystem root"));
}

#[test]
fn validation_sync_updates_ancestor_and_uninit_cancels_or_removes_it() {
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
    for (name, cwd, args, answer_yes) in [
        ("force from child", child.as_path(), vec!["uninit", "--force"], false),
        ("yes from child", child.as_path(), vec!["uninit"], true),
        ("explicit child", p.0.as_path(), vec!["uninit", "--force", child.to_str().unwrap()], false),
        ("dot from child", child.as_path(), vec!["uninit", "--force", "."], false),
    ] {
        let result = if answer_yes {
            run_with_yes(cwd, &state, &env, &args)
        } else {
            run_env(cwd, &state, &env, &args)
        };
        assert_eq!(result.0, 0, "{name}: {}", result.1);
        assert!(result.1.contains(&format!("Ting is not initialized in {}", child.display())), "{name}: {}", result.1);
        assert!(database_path(&p.0).is_file(), "{name}");
    }
    assert_eq!(run_env(&p.0, &state, &env, &["sync", "-q"]), (0, String::new()));
    let removed = run_with_yes(&p.0, &state, &env, &["uninit"]);
    assert_eq!(removed.0, 0, "{}", removed.1);
    assert!(removed.1.contains("Continue? (y/N)") && removed.1.contains(&format!("Removed Ting from {}", p.0.display())), "{}", removed.1);
    assert!(!p.0.join(DEFAULT_INDEX_DIR).exists());
}

#[test]
fn validation_uninit_live_wal_index_is_removed_after_release() {
    let _slot = process_slot(false);
    let p = Project::new();
    #[cfg(unix)]
    let _server = ServerGuard::new(&p);
    let env = [("CCTING_NO_WATCH", "1")];
    let state = p.0.join("state");
    p.init_env(&env);
    let warm = run_env(&p.0, &state, &env, &["sync"]);
    assert_eq!(warm.0, 0, "{}", warm.1);
    p.source("updated");
    let synced = run_env(&p.0, &state, &env, &["sync"]);
    assert_eq!(synced.0, 0, "{}", synced.1);
    assert!(synced.1.contains("Synced 1 changed files"), "{}", synced.1);
    assert!(state.join("server.pid").is_file());
    let wal = p.0.join(DEFAULT_INDEX_DIR).join("ccting.db-wal");
    assert!(std::fs::metadata(&wal).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0), "expected a non-empty WAL before uninit: {}", wal.display());
    let result = run_output(&p.0, &state, &env, &["uninit", "--force"]);
    assert_eq!(result.status.code(), Some(0), "{}", String::from_utf8_lossy(&result.stderr));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).exists());
    assert!(String::from_utf8_lossy(&result.stdout).contains(&format!("Removed Ting from {}", p.0.display())), "{}", String::from_utf8_lossy(&result.stdout));
}

fn index_snapshot(dir: &Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
    let mut entries: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().map(|entry| {
        let entry = entry.unwrap();
        (entry.file_name(), std::fs::read(entry.path()).unwrap())
    }).collect();
    entries.sort();
    entries
}

fn uninit_foreign_case(name: &str) {
    let _slot = process_slot(false);
    let p = Project::new();
    #[cfg(unix)]
    let _server = ServerGuard::new(&p);
    let db = database_path(&p.0);
    let dir = db.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    if name == "ting_store_hot_journal" || name == "ting_store_wal" {
        Store::open_writer(&db).unwrap().close().unwrap();
    }
    match name {
        "foreign_journal" | "ting_store_hot_journal" => {
            let fixture = p.0.join("fixture.db");
            let conn = rusqlite::Connection::open(&fixture).unwrap();
            conn.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA cache_size=1; CREATE TABLE fixture(x); WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<100) INSERT INTO fixture SELECT randomblob(3000) FROM n; BEGIN IMMEDIATE; UPDATE fixture SET x=randomblob(3000);").unwrap();
            let journal = std::fs::read(p.0.join("fixture.db-journal")).unwrap();
            assert_eq!(&journal[..8], &[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7], "fixture must be a hot journal");
            std::fs::write(dir.join("ccting.db-journal"), journal).unwrap();
            if name == "foreign_journal" { std::fs::write(&db, vec![b'x'; 512]).unwrap(); }
        }
        "foreign_wal" | "ting_store_wal" => {
            if name == "foreign_wal" { std::fs::write(&db, vec![b'x'; 512]).unwrap(); }
            std::fs::write(dir.join("ccting.db-wal"), b"foreign wal contents").unwrap();
        }
        #[cfg(unix)]
        "headerless_key_in_backup" => {
            use std::os::unix::fs::PermissionsExt;
            let backup = p.0.join(".mootx01-key-backup");
            std::fs::create_dir(&backup).unwrap();
            std::fs::set_permissions(&backup, std::fs::Permissions::from_mode(0o700)).unwrap();
            let path = dir.to_str().unwrap().as_bytes();
            let hash = path.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3));
            let mut record = vec![42u8; 32];
            record.extend_from_slice(path);
            std::fs::write(backup.join(format!("{hash:016x}")), record).unwrap();
            std::fs::write(&db, vec![b'x'; 512]).unwrap();
        }
        "sqlite_zero" | "sqlite_seven" | "unknown_unreadable" => {
            let conn = rusqlite::Connection::open(&db).unwrap();
            conn.execute_batch(if name == "sqlite_seven" {
                "CREATE TABLE foreign_table(x); PRAGMA user_version=7;"
            } else {
                "CREATE TABLE foreign_table(x);"
            }).unwrap();
        }
        _ => unreachable!(),
    }
    let before = index_snapshot(dir);
    #[cfg(unix)]
    if name == "unknown_unreadable" {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o000)).unwrap();
    }
    let mut env = vec![("CCTING_NO_WATCH", "1"), ("CCTING_UNICODE", "1")];
    if name == "headerless_key_in_backup" { env.push(("HOME", p.0.to_str().unwrap())); }
    let result = run_output(&p.0, &p.0.join("state"), &env, &["uninit", "--force"]);
    #[cfg(unix)]
    if name == "unknown_unreadable" && db.exists() {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let stdout = String::from_utf8_lossy(&result.stdout);
    if matches!(name, "foreign_journal" | "foreign_wal" | "ting_store_hot_journal" | "ting_store_wal") {
        assert_eq!(result.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&result.stderr));
        assert!(stdout.contains("Kept ccting.db (foreign)"), "{name}: {stdout}");
        let side = if name.ends_with("journal") { "ccting.db-journal" } else { "ccting.db-wal" };
        assert!(stdout.contains(&format!("Kept {side} (foreign)")), "{name}: {stdout}");
        let summary = format!("Removed Ting's files from {}; the kept entries stay", p.0.display());
        assert!(stdout.contains(&summary), "{name}: {stdout}");
        assert!(stdout.find("Kept ccting.db (foreign)") < stdout.find(&summary), "{name}: {stdout}");
        assert!(stdout.find(&format!("Kept {side} (foreign)")) < stdout.find(&summary), "{name}: {stdout}");
    } else {
        assert_eq!(result.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&result.stderr));
        assert_eq!(stdout, format!("⚠ Ting is not initialized in {}\n", p.0.display()), "{name}");
    }
    assert_eq!(index_snapshot(dir), before, "{name}: index folder changed");
}

macro_rules! uninit_foreign_rows {
    ($($name:ident),* $(,)?) => { $(
        #[test]
        fn $name() { uninit_foreign_case(stringify!($name).trim_start_matches("validation_uninit_")); }
    )* };
}

uninit_foreign_rows!(
    validation_uninit_foreign_journal,
    validation_uninit_foreign_wal,
    validation_uninit_ting_store_hot_journal,
    validation_uninit_ting_store_wal,
    validation_uninit_sqlite_zero,
    validation_uninit_sqlite_seven,
);

#[cfg(unix)]
uninit_foreign_rows!(validation_uninit_unknown_unreadable, validation_uninit_headerless_key_in_backup);

#[cfg(unix)]
#[test]
fn validation_uninit_refuses_a_live_holder() {
    let _slot = process_slot(false);
    let p = Project::new();
    let server = ServerGuard::new(&p);
    p.init();
    let dir = p.0.join(DEFAULT_INDEX_DIR);
    let record = "{\"pid\":1,\"mode\":\"builder\",\"startedAt\":1}\n";
    std::fs::write(dir.join("writer.pid"), record).unwrap();
    let result = run_output(&p.0, &server.state, &[], &["uninit", "--force"]);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("Failed to uninitialize:"), "{stderr}");
    assert!(stderr.contains("writer lock held by PID 1"), "{stderr}");
    assert!(dir.is_dir());
    assert_eq!(std::fs::read_to_string(dir.join("writer.pid")).unwrap(), record);
}

#[cfg(unix)]
#[test]
fn validation_uninit_failure_names_what_is_left() {
    use std::os::unix::fs::PermissionsExt;
    let _slot = process_slot(false);
    let p = Project::new();
    let server = ServerGuard::new(&p);
    p.init();
    let db = database_path(&p.0);
    let rebuild = db.parent().unwrap().join("rebuild");
    std::fs::create_dir(&rebuild).unwrap();
    std::fs::write(rebuild.join(SEARCH_INDEX_FILENAME), b"search index").unwrap();
    std::fs::set_permissions(&rebuild, std::fs::Permissions::from_mode(0o500)).unwrap();
    let result = run_output(&p.0, &server.state, &[], &["uninit", "--force"]);
    std::fs::set_permissions(&rebuild, std::fs::Permissions::from_mode(0o700)).unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("Failed to uninitialize:"), "{stderr}");
    assert!(stderr.contains("not removed:"), "{stderr}");
    assert!(db.is_file());
}

#[cfg(unix)]
#[test]
fn validation_uninit_without_a_folder_removes_the_default_folder_when_the_server_names_another() {
    let _slot = process_slot(false);
    let p = Project::new();
    let server = ServerGuard::new(&p);
    let custom = [("CCTING_DIR", ".custom"), ("CCTING_NO_WATCH", "1")];
    p.init_env(&custom);
    let default_db = database_path(&p.0);
    std::fs::create_dir_all(default_db.parent().unwrap()).unwrap();
    Store::open_writer(&default_db).unwrap().close().unwrap();
    let custom_dir = p.0.join(".custom");
    let lasting = |dir: &Path| -> Vec<_> {
        index_snapshot(dir).into_iter()
            .map(|(name, bytes)| {
                let held = ["-shm", "-wal"].iter().any(|side| name.to_string_lossy().ends_with(side));
                (name, if held { Vec::new() } else { bytes })
            })
            .collect()
    };
    let pinned = run_env(&p.0, &server.state, &custom, &["project", "pin", "."]);
    assert_eq!(pinned.0, 0, "{}", pinned.1);
    let projects_before = run_env(&p.0, &server.state, &custom, &["project", "list"]);
    assert_eq!(projects_before.0, 0, "{}", projects_before.1);
    assert!(projects_before.1.contains(&p.0.display().to_string()), "{}", projects_before.1);
    let custom_before = lasting(&custom_dir);
    assert!(custom_before.iter().any(|(name, _)| name == DATABASE_FILENAME), "{custom_before:?}");
    let result = run_env(&p.0, &server.state, &[("CCTING_NO_WATCH", "1")], &["uninit", "--force"]);
    assert_eq!(result.0, 0, "{}", result.1);
    assert!(result.1.contains(&format!("Removed Ting from {}", p.0.display())), "{}", result.1);
    assert!(!p.0.join(DEFAULT_INDEX_DIR).exists(), "the default folder is removed");
    assert_eq!(lasting(&custom_dir), custom_before, "the server's own folder is untouched");
    assert_eq!(run_env(&p.0, &server.state, &custom, &["project", "list"]), projects_before, "the registry record is untouched");
}

#[cfg(unix)]
#[test]
fn validation_index_and_sync_without_a_folder_land_in_the_default_folder_when_the_server_names_another() {
    let _slot = process_slot(false);
    let p = Project::new();
    let server = ServerGuard::new(&p);
    let custom = [("CCTING_DIR", ".custom"), ("CCTING_NO_WATCH", "1")];
    let env = [("CCTING_NO_WATCH", "1")];
    p.init_env(&custom);
    let default_db = database_path(&p.0);
    std::fs::create_dir_all(default_db.parent().unwrap()).unwrap();
    Store::open_writer(&default_db).unwrap().close().unwrap();
    let custom_dir = p.0.join(".custom");
    let lasting = |dir: &Path| -> Vec<_> {
        index_snapshot(dir).into_iter()
            .map(|(name, bytes)| {
                let held = ["-shm", "-wal"].iter().any(|side| name.to_string_lossy().ends_with(side));
                (name, if held { Vec::new() } else { bytes })
            })
            .collect()
    };
    let custom_before = lasting(&custom_dir);
    assert!(custom_before.iter().any(|(name, _)| name == DATABASE_FILENAME), "{custom_before:?}");
    let indexed = run_env(&p.0, &server.state, &env, &["index", "--quiet"]);
    assert_eq!(indexed.0, 0, "{}", indexed.1);
    assert!(default_db.is_file());
    assert!(names_at(&default_db).iter().any(|name| name == "alpha"));
    p.source("changed");
    let synced = run_env(&p.0, &server.state, &env, &["sync"]);
    assert_eq!(synced.0, 0, "{}", synced.1);
    assert!(names_at(&default_db).iter().any(|name| name == "changed"));
    assert_eq!(lasting(&custom_dir), custom_before, "the server's own folder is untouched");
    assert!(!names_at(&custom_dir.join(DATABASE_FILENAME)).iter().any(|name| name == "changed"));
}

#[cfg(unix)]
#[test]
fn validation_uninit_unlinks_a_linked_index_folder() {
    use std::os::unix::fs::symlink;
    let _slot = process_slot(false);
    let p = Project::new();
    let server = ServerGuard::new(&p);
    let target = p.0.join("target-index");
    std::fs::create_dir(&target).unwrap();
    Store::open_writer(&target.join(DATABASE_FILENAME)).unwrap().close().unwrap();
    let before = index_snapshot(&target);
    let link = p.0.join(DEFAULT_INDEX_DIR);
    symlink(&target, &link).unwrap();
    let result = run_output(&p.0, &server.state, &[], &["uninit", "--force"]);
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(result.status.code(), Some(0), "{}", String::from_utf8_lossy(&result.stderr));
    assert!(std::fs::symlink_metadata(&link).is_err());
    assert!(target.is_dir());
    assert!(index_snapshot(&target) == before, "linked index target changed");
    let unlinked = format!("Removed the link {DEFAULT_INDEX_DIR}; its target was left in place");
    let summary = format!("Removed Ting from {}", p.0.display());
    assert!(stdout.contains(&unlinked), "{stdout}");
    assert!(stdout.contains(&summary), "{stdout}");
    assert!(stdout.find(&unlinked) < stdout.find(&summary), "{stdout}");
}

#[test]
fn validation_a_tableless_sqlite_file_is_repaired_by_init_without_an_already_initialized_message() {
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

#[test]
fn validation_init_offers_disabled_watch_hooks_on_both_paths_and_uninit_removes_only_its_blocks() {
    let _slot = process_slot(false);
    for already_initialized in [false, true] {
        let p = Project::new(); p.source("alpha");
        assert!(Command::new("git").args(["init", "-q"]).current_dir(&p.0).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").status().unwrap().success());
        let hook = p.0.join(".git/hooks/post-commit");
        std::fs::write(&hook, "#!/bin/sh\n# user hook\necho user\n").unwrap();
        if already_initialized { p.init(); }
        let output = Command::new(env!("CARGO_BIN_EXE_ccting")).args(["init", "--yes"]).current_dir(&p.0)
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

#[test]
fn validation_init_help_documents_yes_and_legacy_index() {
    let _slot = process_slot(false);
    let p = Project::new(); let r = p.run(&["init", "--help"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("-y, --yes")); assert!(r.1.contains("-i, --index"));
}

#[cfg(unix)]
struct ServerGuard {
    state: PathBuf,
    created: std::time::SystemTime,
}

#[cfg(unix)]
impl ServerGuard {
    fn new(p: &Project) -> Self {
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
#[test]
fn validation_recovery_cli_sync_prints_the_summary_of_an_edit() {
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
#[test]
fn validation_recovery_cli_sync_refuses_a_live_foreign_writer_through_a_started_server() {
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
#[test]
fn validation_recovery_cli_sync_exits_one_when_the_owner_resolution_fails() {
    let _slot = process_slot(false);
    let p = resolution_failing_project();
    let server = ServerGuard::new(&p);
    let env = [("CCTING_NO_WATCH", "1")];
    let warm = run_output(&p.0, &server.state, &env, &["sync"]);
    assert_eq!(warm.status.code(), Some(0), "{}", String::from_utf8_lossy(&warm.stderr));
    fail_next_resolution(&p);
    let r = run_output(&p.0, &server.state, &env, &["sync"]);
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("Failed to sync:"), "{stderr}");
    assert!(stderr.contains("refused by the fixture"), "{stderr}");
    assert!(!stderr.contains("does not hold"), "{stderr}");
    assert!(server.state.join("server.pid").is_file());
}

#[cfg(unix)]
#[test]
fn validation_recovery_cli_sync_exits_one_when_the_owner_resolution_fails_quiet() {
    let _slot = process_slot(false);
    let p = resolution_failing_project();
    let server = ServerGuard::new(&p);
    let env = [("CCTING_NO_WATCH", "1")];
    let warm = run_output(&p.0, &server.state, &env, &["sync"]);
    assert_eq!(warm.status.code(), Some(0), "{}", String::from_utf8_lossy(&warm.stderr));
    fail_next_resolution(&p);
    let r = run_output(&p.0, &server.state, &env, &["sync", "--quiet"]);
    assert_eq!(r.status.code(), Some(1));
    assert!(r.stdout.is_empty(), "{}", String::from_utf8_lossy(&r.stdout));
    assert!(r.stderr.is_empty(), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(server.state.join("server.pid").is_file());
}

#[cfg(unix)]
#[test]
fn validation_recovery_cli_sync_refuses_a_live_writer_in_the_owner_data_directory() {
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

#[test]
fn validation_selected_target_rebuild_from_a_child_writes_the_custom_target() {
    let _slot = process_slot(false);
    // The custom folder is selected once for the nearest project root, and the rebuild scans that root's files,
    // not the child folder the command ran from.
    let p = Project::new(); p.source("alpha");
    let state = p.0.join("state");
    let custom = [("CCTING_DIR", ".custom")];
    let r = run_env(&p.0, &state, &custom, &["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    p.source("replacement");
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run_env(&child, &state, &custom, &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).exists());
    let names = names_at(&p.0.join(".custom").join(DATABASE_FILENAME));
    assert!(names.iter().any(|n| n == "replacement"), "{names:?}");
    assert!(!names.iter().any(|n| n == "alpha"), "{names:?}");
}

#[cfg(unix)]
#[test]
fn validation_selected_target_rebuild_then_sync_reuses_the_database_file() {
    let _slot = process_slot(false);
    use std::os::unix::fs::MetadataExt;
    let p = Project::new();
    let _server = ServerGuard::new(&p);
    let env = [("CCTING_NO_WATCH", "1")];
    let state = p.0.join("state");
    p.init_env(&env); p.source("replacement");
    let r = run_env(&p.0, &state, &env, &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    let rebuilt = std::fs::metadata(database_path(&p.0)).unwrap().ino();
    p.source("updated");
    let r = run_env(&p.0, &state, &env, &["sync"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert_eq!(std::fs::metadata(database_path(&p.0)).unwrap().ino(), rebuilt, "sync must reuse the file the rebuild wrote");
    assert!(p.names().iter().any(|n| n == "updated"));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).join("rebuild.pid").exists());
}
