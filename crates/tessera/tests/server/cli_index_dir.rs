// codechi:test rit
//! CLI requests select their own index folder; MCP sessions keep the machine server's folder (rule 39).
#![cfg(unix)]

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ::host_lock::writer::{read_index_identity_at_database, release_writer_lock_at_path, try_acquire_writer_lock_at_path_in};
use ::host_lock::writer::{WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::index::{build_project_index, IndexOptions};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use serde_json::{json, Value};

use crate::cli_server::Server;
use crate::fixture::{git, init_repo, TempDir};
use crate::process_slot::process_slot;

/// How long `cli_builder_folder_case` polls for the builder's lock or answer before it fails the test. It only stops a
/// builder that never produces the outcome from hanging the run, and it measures no speed.
const HANG_GUARD: Duration = Duration::from_secs(300);

struct Fixture {
    temp: TempDir,
    root: PathBuf,
    locks: Vec<PathBuf>,
}

impl Fixture {
    fn new(custom: bool) -> Self {
        assert!(
            std::env::var_os("CCTING_DIR").is_none(),
            "run with CCTING_DIR unset: the index builds and the server's own data folder are read from it"
        );
        let temp = TempDir::new("cli-index-folder");
        let root = init_repo(&temp.path.join("repo"));
        std::fs::write(root.join(".gitignore"), ".custom/\n").unwrap();
        if custom {
            // Two files only the `.custom` index holds, so its file count (3, with the repository's main.ts)
            // differs from the default folder's index's (2: main.ts and default_only.ts).
            std::fs::write(root.join("custom_only.ts"), "export const customOnly = 1;\n").unwrap();
            std::fs::write(root.join("custom_two.ts"), "export const customTwo = 2;\n").unwrap();
            build(&root);
            std::fs::rename(root.join(DEFAULT_INDEX_DIR), root.join(".custom")).unwrap();
            std::fs::remove_file(root.join("custom_only.ts")).unwrap();
            std::fs::remove_file(root.join("custom_two.ts")).unwrap();
        }
        std::fs::write(root.join("default_only.ts"), "export const defaultOnly = 1;\n").unwrap();
        build(&root);
        let mut locks = Vec::new();
        for folder in if custom { vec![".custom", DEFAULT_INDEX_DIR] } else { vec![DEFAULT_INDEX_DIR] } {
            locks.push(hold(&root, folder, WRITER_LOCK_FILE));
        }
        Self { temp, root, locks }
    }

    fn start(&self) -> Server {
        self.start_with_folder(None)
    }

    fn start_with_folder(&self, folder: Option<&str>) -> Server {
        let server = Server::outside_root();
        // Start the detached server without opening either fixture index.
        let mut command = server.command(&self.temp.path);
        match folder {
            Some(folder) => command.env("CCTING_DIR", folder),
            None => command.env_remove("CCTING_DIR"),
        };
        let output = command.args(["status", "-j"]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        server
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for lock in &self.locks {
            release_writer_lock_at_path(lock);
        }
    }
}

/// Takes `file` in `root`'s data folder `folder` for this process, stamped with that folder's database identity.
fn hold(root: &Path, folder: &str, file: &str) -> PathBuf {
    let db = root.join(folder).join(database_path(root).file_name().unwrap());
    let lock = db.with_file_name(file);
    let named = (folder != DEFAULT_INDEX_DIR).then_some(folder);
    let held = try_acquire_writer_lock_at_path_in(root, &lock, "test-hold", named, || read_index_identity_at_database(&db));
    assert!(matches!(held, Ok(WriterAcquire::Acquired { .. })), "{held:?}");
    lock
}

fn build(root: &Path) {
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let result = build_project_index(root, &database_path(root), &options, Duration::from_secs(30), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
}

fn cli(server: &Server, root: &Path, args: &[&str]) -> String {
    cli_with_folder(server, root, args, Some(".custom"))
}

fn cli_with_folder(server: &Server, root: &Path, args: &[&str], folder: Option<&str>) -> String {
    let mut command = server.command(root);
    match folder {
        Some(folder) => command.env("CCTING_DIR", folder),
        None => command.env_remove("CCTING_DIR"),
    };
    let output = command.args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn zit_unset_cli_folder_ignores_the_servers_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(false);
    let server = fixture.start_with_folder(Some(".srv"));
    let output = cli_with_folder(&server, &fixture.root, &["status", "-j"], None);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["indexPath"], json!(fixture.root.join(DEFAULT_INDEX_DIR)), "{status}");
    assert_eq!(status["initialized"], true, "{status}");
    assert_eq!(status["fileCount"], 2, "{status}");
}

#[test]
fn zit_tool_call_answers_from_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let answer = cli(&server, &fixture.root, &["explore", "customOnly"]);
    assert!(answer.contains("custom_only.ts"), "{answer}");
    assert!(!answer.contains("default_only.ts"), "{answer}");
}

#[test]
fn zit_status_uses_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let output = cli(&server, &fixture.root, &["status", "-j"]);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["indexPath"], json!(fixture.root.join(".custom")), "{status}");
    assert_eq!(status["fileCount"], 3, "{status}");
}

#[test]
fn zit_files_uses_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let files = cli(&server, &fixture.root, &["files"]);
    assert!(files.contains("custom_only.ts"), "{files}");
    assert!(!files.contains("default_only.ts"), "{files}");
}

#[test]
fn zit_status_missing_cli_folder_is_not_initialized() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(false);
    let server = fixture.start();
    let output = cli(&server, &fixture.root, &["status", "-j"]);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["initialized"], false, "{status}");
    assert_eq!(status["indexPath"], json!(fixture.root.join(".custom")), "{status}");
}

#[test]
fn zit_mcp_keeps_server_folder_after_cli_override() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    cli(&server, &fixture.root, &["files"]);
    let lock: Value = serde_json::from_slice(&std::fs::read(server.state.join("server.pid")).unwrap()).unwrap();
    let mut writer = UnixStream::connect(lock["socketPath"].as_str().unwrap()).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "launchDir": fixture.root, "focus": [], "tools": ""})).unwrap();
    writeln!(writer, "{}", json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{"name":"files", "arguments":{"projectPath":fixture.root, "format":"flat"}}})).unwrap();
    line.clear();
    reader.read_line(&mut line).unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(answer["id"], 1, "{answer}");
    assert_ne!(answer["result"]["isError"], true, "{answer}");
    let files = answer["result"]["content"][0]["text"].as_str().unwrap();
    assert!(files.contains("default_only.ts"), "{files}");
    assert!(!files.contains("custom_only.ts"), "{files}");
}

/// `status` reads the rebuild lock of the CLI's folder: this process (live, not the server) holding `rebuild.pid` in
/// `.custom` is a rebuild there, and holding it in the default folder only is none.
#[test]
fn zit_status_reports_a_rebuild_in_the_cli_folder() {
    let _slot = process_slot(false);
    let mut fixture = Fixture::new(true);
    let server = fixture.start();
    let rebuild = |fixture: &Fixture| -> Value {
        let status: Value = serde_json::from_str(&cli(&server, &fixture.root, &["status", "-j"])).unwrap();
        status["rebuildInProgress"].clone()
    };
    let custom = hold(&fixture.root, ".custom", REBUILD_LOCK_FILE);
    fixture.locks.push(custom.clone());
    assert_eq!(rebuild(&fixture), true);
    release_writer_lock_at_path(&custom);
    let default = hold(&fixture.root, DEFAULT_INDEX_DIR, REBUILD_LOCK_FILE);
    fixture.locks.push(default);
    assert_eq!(rebuild(&fixture), false);
}

fn prompt_hook(server: &Server, root: &Path) -> String {
    let mut child = server.command(root)
        .env("CCTING_DIR", ".custom")
        .arg("prompt-hook")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn().unwrap();
    // Names a symbol of each index, so a hook that reads the default folder instead of `.custom` answers, unless a
    // rebuild holds the default folder.
    let prompt = "where are customOnly and defaultOnly defined";
    if let Err(e) = write!(child.stdin.take().unwrap(), "{}", json!({"prompt": prompt, "cwd": root})) {
        // If the hook has already exited when this write runs, it fails with BrokenPipe; its exit and output are checked below.
        assert_eq!(e.kind(), ErrorKind::BrokenPipe, "stdin write: {e}");
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn prompt_folder_case(custom: bool, has_answer: bool) {
    let _slot = process_slot(false);
    let fixture = Fixture::new(custom);
    let server = fixture.start();
    let answer = prompt_hook(&server, &fixture.root);
    if has_answer {
        assert!(answer.contains("custom_only.ts"), "{answer}");
    } else {
        assert!(answer.is_empty(), "{answer}");
    }
}

fn prompt_rebuild_case(folder: &str, has_answer: bool) {
    let _slot = process_slot(false);
    let mut fixture = Fixture::new(true);
    let server = fixture.start();
    fixture.locks.push(hold(&fixture.root, folder, REBUILD_LOCK_FILE));
    let answer = prompt_hook(&server, &fixture.root);
    if has_answer {
        assert!(answer.contains("custom_only.ts"), "{answer}");
    } else {
        assert!(answer.is_empty(), "{answer}");
    }
}

fn nav_rebuild_case(folder: &str, has_warning: bool) {
    let _slot = process_slot(false);
    let mut fixture = Fixture::new(true);
    let server = fixture.start();
    fixture.locks.push(hold(&fixture.root, folder, REBUILD_LOCK_FILE));
    let output = server.command(&fixture.root).env("CCTING_DIR", ".custom").arg("files").output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(stderr.lines().any(|line| line.contains("An index rebuild") && line.contains("is running in another process")), has_warning, "{stderr}");
}

macro_rules! cli_folder_cases {
    ($case:ident; $($name:ident => ($($arg:expr),*)),+ $(,)?) => {
        $(#[test] fn $name() { $case($($arg),*); })+
    };
}

cli_folder_cases!(prompt_folder_case;
    zit_cli_folder_b2_prompt_indexed => (true, true),
    zit_cli_folder_b2_prompt_uninitialized => (false, false),
);
cli_folder_cases!(prompt_rebuild_case;
    zit_cli_folder_b2_prompt_custom_rebuild => (".custom", false),
    zit_cli_folder_b2_prompt_default_rebuild => (DEFAULT_INDEX_DIR, true),
);
cli_folder_cases!(nav_rebuild_case;
    zit_cli_folder_b2_nav_custom_rebuild => (".custom", true),
    zit_cli_folder_b2_nav_default_rebuild => (DEFAULT_INDEX_DIR, false),
);

fn cli_builder_folder_case(operation: &str) {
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

cli_folder_cases!(cli_builder_folder_case;
    zit_cli_folder_b1b_ensure => ("ensure"),
    zit_cli_folder_b1b_first_open_sync => ("first_open_sync"),
    zit_cli_folder_b1b_sync => ("sync"),
    zit_cli_folder_b1b_tool_ensure => ("tool_ensure"),
    zit_cli_folder_b1b_tool_fresh_sync => ("tool_fresh_sync"),
);

#[test]
fn zit_cli_folder_b1b_seed() {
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

#[test]
fn zit_cli_folder_b1b_quiet_sync_no_daemon_notice() {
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
