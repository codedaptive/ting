// codechi:test rit
//! Pinned fork init/index path, schema-less repair, and maintenance command contracts.

use crate::process_slot::process_slot;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use ::shared::PROGRAM_NAME;
use ::shared::UNATTENDED_PROGRAM_NAME;
use ::store::location::{database_path, DATABASE_FILENAME, DEFAULT_INDEX_DIR};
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

fn run_answering_yes(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> std::process::Output {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_ccting")).args(args).current_dir(cwd)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .env("CCTING_STATE_DIR", state).env_remove("CCTING_NO_DAEMON")
        .env("CCTING_NO_WATCHDOG", "1").env("CCTING_PPID_POLL_MS", "0")
        .env("CCTING_NO_WATCH", "0").env("NO_COLOR", "1")
        .env_remove("CCTING_DIR").envs(env.iter().copied()).spawn().unwrap();
    if let Err(error) = child.stdin.take().unwrap().write_all(b"y\n") {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().unwrap()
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
fn validation_sync_updates_ancestor_and_uninit_removes_only_its_own_index() {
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
    let child_answer = run_env(&child, &state, &env, &["uninit", "--force"]);
    assert_eq!(child_answer.0, 0, "{}", child_answer.1);
    assert!(child_answer.1.contains(&format!("Ting is not initialized in {}", child.display())), "{}", child_answer.1);
    assert!(database_path(&p.0).is_file());
    assert!(p.names().iter().any(|n| n == "updated"));
    let removed = run_env(&p.0, &state, &env, &["uninit", "-f"]);
    assert_eq!(removed.0, 0, "{}", removed.1);
    assert!(removed.1.contains("Removed Ting from"), "{}", removed.1);
    assert!(!p.0.join(DEFAULT_INDEX_DIR).exists());
    assert_eq!(run_env(&p.0, &state, &env, &["sync", "-q"]), (1, String::new()));
}

#[cfg(unix)]
#[test]
fn validation_uninit_only_removes_the_selected_index() {
    let _slot = process_slot(false);
    for (case, explicit, prompt, parent) in [
        ("child force", false, false, false),
        ("child prompt", false, true, false),
        ("explicit child force", true, false, false),
        ("parent prompt", false, true, true),
    ] {
        let p = Project::new();
        let _server = ServerGuard::new(&p);
        p.init_env(&[("CCTING_NO_WATCH", "1")]);
        let child = p.0.join("child");
        std::fs::create_dir(&child).unwrap();
        let state = p.0.join("state");
        let cwd = if explicit || parent { &p.0 } else { &child };
        let args = if explicit { vec!["uninit", "--force", child.to_str().unwrap()] }
            else if prompt { vec!["uninit"] } else { vec!["uninit", "--force"] };
        let output = if prompt { run_answering_yes(cwd, &state, &[("CCTING_NO_WATCH", "1")], &args) }
            else { run_output(cwd, &state, &[("CCTING_NO_WATCH", "1")], &args) };
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(0), "{case}: {stdout} {}", String::from_utf8_lossy(&output.stderr));
        if parent {
            assert!(stdout.contains("Removed Ting from"), "{case}: {stdout}");
            assert!(!p.0.join(DEFAULT_INDEX_DIR).exists(), "{case}");
        } else {
            assert!(stdout.contains(&format!("Ting is not initialized in {}", child.display())), "{case}: {stdout}");
            assert!(database_path(&p.0).is_file(), "{case}");
            assert!(p.names().iter().any(|name| name == "alpha"), "{case}");
        }
    }
}

fn index_snapshot(dir: &Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().map(|entry| {
        let entry = entry.unwrap();
        (entry.file_name(), std::fs::read(entry.path()).unwrap())
    }).collect();
    entries.sort();
    entries
}

#[cfg(unix)]
fn index_tree_snapshot(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    fn visit(root: &Path, dir: &Path, entries: &mut Vec<(PathBuf, Option<Vec<u8>>)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let name = path.strip_prefix(root).unwrap().to_path_buf();
            if entry.file_type().unwrap().is_dir() {
                entries.push((name, None));
                visit(root, &path, entries);
            } else {
                entries.push((name, Some(std::fs::read(path).unwrap())));
            }
        }
    }
    let mut entries = Vec::new();
    visit(root, root, &mut entries);
    entries.sort();
    entries
}

#[cfg(unix)]
#[test]
fn validation_unset_cli_folder_never_writes_or_removes_server_custom_index() {
    let _slot = process_slot(false);
    let p = Project::new();
    let _server = ServerGuard::new(&p);
    let state = p.0.join("state");
    let custom_env = [("CCTING_DIR", ".custom"), ("CCTING_NO_WATCH", "1")];
    p.init_env(&custom_env);
    assert!(state.join("server.pid").is_file());
    let custom = p.0.join(".custom");
    assert!(custom.join(DATABASE_FILENAME).is_file());
    let before = index_tree_snapshot(&custom);

    let default = p.0.join(DEFAULT_INDEX_DIR);
    std::fs::create_dir_all(&default).unwrap();
    Store::open_writer(&default.join(DATABASE_FILENAME)).unwrap().close().unwrap();
    let env = [("CCTING_NO_WATCH", "1")];
    let indexed = run_env(&p.0, &state, &env, &["index"]);
    assert_eq!(indexed.0, 0, "{}", indexed.1);
    assert!(default.join(DATABASE_FILENAME).is_file());
    assert!(names_at(&default.join(DATABASE_FILENAME)).iter().any(|name| name == "alpha"));
    assert_eq!(index_tree_snapshot(&custom), before);

    let synced = run_env(&p.0, &state, &env, &["sync"]);
    assert_eq!(synced.0, 0, "{}", synced.1);
    assert_eq!(index_tree_snapshot(&custom), before);
    let registry = state.join("ccting-graphs.db");
    let registry_before = std::fs::read(&registry).ok();
    let removed = run_env(&p.0, &state, &env, &["uninit", "--force"]);
    assert_eq!(removed.0, 0, "{}", removed.1);
    assert!(removed.1.contains(&format!("Removed Ting from {}", p.0.display())), "{}", removed.1);
    assert!(!default.exists());
    assert_eq!(index_tree_snapshot(&custom), before);
    if let Some(bytes) = registry_before {
        assert_eq!(std::fs::read(registry).unwrap(), bytes);
    }
}

fn uninit_foreign_case(case: &str) {
    let _slot = process_slot(false);
    let p = Project::new();
    #[cfg(unix)]
    let _server = ServerGuard::new(&p);
    let db = database_path(&p.0);
    let dir = db.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    match case {
        "sqlite_zero" | "sqlite_seven" => {
            let conn = rusqlite::Connection::open(&db).unwrap();
            conn.execute_batch(if case == "sqlite_zero" {
                "CREATE TABLE foreign_table(x); PRAGMA user_version=0;"
            } else {
                "CREATE TABLE foreign_table(x); PRAGMA user_version=7;"
            }).unwrap();
        }
        "journal" | "wal" => {
            std::fs::write(&db, vec![b'x'; 512]).unwrap();
            std::fs::write(dir.join(format!("{DATABASE_FILENAME}-{case}")), b"pending sidecar").unwrap();
        }
        _ => unreachable!(),
    }
    let before = index_snapshot(dir);
    let output = run_output(&p.0, &p.0.join("state"), &[("CCTING_NO_WATCH", "1")], &["uninit", "--force"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{case}: {stdout} {}", String::from_utf8_lossy(&output.stderr));
    if case.starts_with("sqlite_") {
        assert!(stdout.contains(&format!("Ting is not initialized in {}", p.0.display())), "{case}: {stdout}");
        assert!(!p.0.join("state/server.pid").exists(), "{case}");
    }
    assert!(stdout.contains(&format!("Kept {} (foreign)", db.display())), "{case}: {stdout}");
    assert_eq!(index_snapshot(dir), before, "{case}: index folder changed");
}

macro_rules! uninit_foreign_rows {
    ($($name:ident => $case:literal),* $(,)?) => { $(
        #[test]
        fn $name() { uninit_foreign_case($case); }
    )* };
}

uninit_foreign_rows!(
    validation_uninit_foreign_sqlite_zero => "sqlite_zero",
    validation_uninit_foreign_sqlite_seven => "sqlite_seven",
    validation_uninit_foreign_journal => "journal",
    validation_uninit_foreign_wal => "wal",
);

fn uninit_live_case(keep: bool) {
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
    let dir = p.0.join(DEFAULT_INDEX_DIR);
    let kept = dir.join("keep.txt");
    if keep {
        std::fs::write(&kept, b"keep these bytes").unwrap();
    }
    let output = run_output(&p.0, &state, &env, &["uninit", "--force"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{stdout} {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains(&format!("Removed Ting from {}", p.0.display())), "{stdout}");
    if keep {
        assert!(stdout.contains(&format!("Kept {} (foreign)", kept.display())), "{stdout}");
        assert_eq!(std::fs::read(&kept).unwrap(), b"keep these bytes");
    } else {
        assert!(!dir.exists());
    }
}

#[test]
fn validation_uninit_live_index_after_sync() { uninit_live_case(false); }

#[test]
fn validation_uninit_live_index_keeps_foreign_file() { uninit_live_case(true); }

#[cfg(unix)]
fn headerless_backup_case(args: &[&str]) {
    use std::os::unix::fs::PermissionsExt;
    let _slot = process_slot(false);
    let p = Project::new();
    let _server = ServerGuard::new(&p);
    let db = database_path(&p.0);
    let dir = db.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    let backup = p.0.join(".mootx01-key-backup");
    std::fs::create_dir(&backup).unwrap();
    std::fs::set_permissions(&backup, std::fs::Permissions::from_mode(0o700)).unwrap();
    let path = dir.to_str().unwrap().as_bytes();
    let hash = path.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3));
    let mut record = vec![42u8; 32];
    record.extend_from_slice(path);
    std::fs::write(backup.join(format!("{hash:016x}")), record).unwrap();
    std::fs::write(&db, vec![b'x'; 512]).unwrap();
    assert!(!dir.join("db.key").exists());
    let output = run_output(&p.0, &p.0.join("state"), &[("HOME", p.0.to_str().unwrap()), ("CCTING_NO_WATCH", "1")], args);
    if args[0] == "uninit" {
        assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(std::fs::read(&db).unwrap(), vec![b'x'; 512]);
    }
    assert!(!dir.join("db.key").exists(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[cfg(unix)]
#[test]
fn validation_uninit_headerless_backup_does_not_restore_key() { headerless_backup_case(&["uninit", "--force"]); }

#[cfg(unix)]
#[test]
fn validation_status_headerless_backup_does_not_restore_key() { headerless_backup_case(&["status"]); }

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
