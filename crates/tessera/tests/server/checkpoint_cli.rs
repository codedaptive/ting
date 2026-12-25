// codechi:test rit
//! `checkpoint [path] [--fresh] [-j]` over a real index, run as the built binary, so the machine server answers it
//! (server spec rules 39 and 40): a synced tree counts 0 pending and is fresh and names the index state it was read
//! from (rule 53), one edit counts 1, `--fresh` with no other writer has the server's builder sync the edit and ends
//! fresh, a writer lock this test process holds makes `--fresh` contention that ends not fresh at its bound with nothing synced, and a
//! store the count cannot read gives pending unknown. The one-edit and unreadable-store tests hold that lock too, so the builder's
//! first-open catch-up cannot change what they count. Each test has its own state dir, so its own server, which
//! `Server`'s drop stops.

use std::path::{Path, PathBuf};
use std::process::Command;

use ::host_lock::writer::{
    read_index_identity_at_database, release_writer_lock_at_path, try_acquire_writer_lock_at_path, WriterAcquire,
};
use ::store::location::WRITER_LOCK_FILE;
use ::index::{build_project_index, IndexOptions};
use ::shared::git::canonical_with_missing_tail;
use ::store::location::database_path;
use serde_json::Value;

use crate::fixture::{init_repo, TempDir};

/// The machine server of one state dir, stopped when dropped.
struct Server {
    state: PathBuf,
}

impl Server {
    /// The binary run from `cwd` against this state dir, with `env` added.
    fn command(&self, cwd: &Path, env: &[(&str, &str)]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccting"));
        command
            .current_dir(cwd)
            .env("CCTING_STATE_DIR", &self.state)
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env_remove("CCTING_NO_DAEMON")
            .envs(env.iter().copied());
        command
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.command(&std::env::temp_dir(), &[]).args(["daemon", "--stop"]).output();
    }
}

/// A git repository (`src/app/main.ts`, committed; the index folder excluded) built into its own index folder
/// (`DEFAULT_INDEX_DIR`), recording no git state.
fn indexed(tag: &str) -> TempDir {
    indexed_with(tag, None)
}

/// As `indexed`, with `git` the version control the build records its revision through (`ccting index` passes
/// `default_vcs()`); `None` records no revision.
fn indexed_with(tag: &str, git: Option<&dyn ::repo_state::Vcs>) -> TempDir {
    let tmp = TempDir::new(tag);
    let root = init_repo(&tmp.path.join("repo"));
    // As `init` does: the data directory with its own `.gitignore`. The repository's `.git/info/exclude` also names
    // the folder, so git shows nothing under it whatever that `.gitignore` says: the index is built at the commit of
    // a clean tree and leaves the builder nothing to fold.
    ::store::location::create_directory(&root).unwrap();
    std::fs::write(root.join(".git/info/exclude"), format!("/{}/\n", ::store::location::DEFAULT_INDEX_DIR)).unwrap();
    let options = IndexOptions { threads: 1, git, ..IndexOptions::default() };
    let built = build_project_index(&root, &database_path(&root), &options, std::time::Duration::from_secs(30), &mut |_| {}, None)
        .unwrap();
    assert!(built.success, "{built:?}");
    tmp
}

/// `checkpoint <args>` run from `cwd` through the server of `tmp`'s state dir: exit code, stdout, stderr.
fn checkpoint(tmp: &TempDir, args: &[&str], cwd: &Path, env: &[(&str, &str)]) -> (i32, String, String) {
    let server = Server { state: tmp.path.join("state") };
    let output = server.command(cwd, env).arg("checkpoint").args(args).output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// Takes the writer lock of `root`'s index for this process, as another writer would, and returns its path for
/// `release_writer_lock_at_path`.
fn hold_writer_lock(root: &Path) -> PathBuf {
    let db = canonical_with_missing_tail(&database_path(root));
    let lock = db.with_file_name(WRITER_LOCK_FILE);
    let held = try_acquire_writer_lock_at_path(root, &lock, "test-hold", || read_index_identity_at_database(&db));
    assert!(matches!(held, Ok(WriterAcquire::Acquired { .. })), "{held:?}");
    lock
}

fn json_line(out: &str) -> Value {
    serde_json::from_str(out.trim_end()).unwrap_or_else(|e| panic!("{e}: {out:?}"))
}

#[test]
fn rit_a_synced_tree_counts_no_file_pending_and_is_fresh() {
    // Built as `ccting index` builds, recording HEAD, so the answer's state names that revision.
    let tmp = indexed_with("checkpoint-synced", Some(&::shared::git::default_vcs()));
    let root = tmp.path.join("repo");
    let (code, out, err) = checkpoint(&tmp, &["-j"], &root, &[]);
    assert_eq!(code, 0, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(0), Value::Bool(true)), "{cp}");
    // A clean tree: git sees no change, so `dirtyHash` is null. The catch-up each hold open queues then writes no row,
    // and the two reads below name the same state (SPEC-ting-server rule 52).
    assert!(cp["dirtyHash"].is_null(), "{cp}");
    // SPEC-ting-server rule 53: the answer names the state it was read from, `indexState` last in JSON and the
    // `Index:` line last in text, the revision being the commit the index was built at.
    let keys: Vec<&str> = cp.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys.last().copied(), Some("indexState"), "{cp}");
    let head = Command::new("git").args(["rev-parse", "HEAD"]).current_dir(&root).output().unwrap();
    let head = String::from_utf8(head.stdout).unwrap().trim().to_string();
    let layer = &cp["indexState"][0];
    assert_eq!(layer["revision"], Value::from(head.as_str()), "{cp}");
    let writes = layer["writes"].as_u64().unwrap_or_else(|| panic!("{cp}"));
    let (code, text, err) = checkpoint(&tmp, &[], &root, &[]);
    assert_eq!(code, 0, "{text}{err}");
    assert_eq!(text.lines().last(), Some(format!("Index: {head} write {writes}").as_str()), "{text}");
}

#[test]
fn rit_one_edited_file_counts_one_pending_and_is_not_fresh() {
    let tmp = indexed("checkpoint-edit");
    let root = tmp.path.join("repo");
    std::fs::write(root.join("src/app/main.ts"), "export const x = 2;\n").unwrap();
    // Held so the server's builder cannot catch the edit up before the count.
    let lock = hold_writer_lock(&root);
    let (code, out, err) = checkpoint(&tmp, &["-j", root.to_str().unwrap()], &tmp.path, &[]);
    release_writer_lock_at_path(&lock);
    assert_eq!(code, 3, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(1), Value::Bool(false)), "{cp}");
}

#[test]
fn rit_a_store_the_count_cannot_read_gives_pending_unknown() {
    let tmp = indexed("checkpoint-unreadable");
    let root = tmp.path.join("repo");
    let connection = rusqlite::Connection::open(database_path(&root)).unwrap();
    connection.execute_batch("DROP TABLE files;").unwrap();
    drop(connection);
    // Held so the server's builder cannot open the writer, whose open would recreate the dropped table empty.
    let lock = hold_writer_lock(&root);
    let (code, out, err) = checkpoint(&tmp, &["-j"], &root, &[]);
    release_writer_lock_at_path(&lock);
    assert_eq!(code, 3, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::Null, Value::Bool(false)), "{cp}");
}

#[test]
fn zit_fresh_with_no_foreign_lock_syncs_the_edit_through_the_builder_and_is_fresh() {
    let tmp = indexed("checkpoint-fresh");
    let root = tmp.path.join("repo");
    std::fs::write(root.join("src/app/main.ts"), "export const x = 4;\n").unwrap();
    let (code, out, err) = checkpoint(&tmp, &["--fresh", "-j"], &root, &[("CCTING_FRESH_TIMEOUT_MS", "20000")]);
    assert_eq!(code, 0, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(0), Value::Bool(true)), "{cp}");
}

#[test]
fn rit_a_writer_lock_held_by_another_process_is_contention_to_the_bound() {
    let tmp = indexed("checkpoint-held");
    let root = tmp.path.join("repo");
    std::fs::write(root.join("src/app/main.ts"), "export const x = 3;\n").unwrap();
    // The index's writer lock, taken by this process: the server's builder is the other writer.
    let lock = hold_writer_lock(&root);

    let (code, out, err) = checkpoint(&tmp, &["--fresh", "-j"], &root, &[("CCTING_FRESH_TIMEOUT_MS", "300")]);
    release_writer_lock_at_path(&lock);
    assert_eq!(code, 3, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!(cp["fresh"], Value::Bool(false), "{cp}");
    assert_eq!(cp["timedOut"], Value::Bool(true), "contention retries to the bound: {cp}");
    assert_eq!(cp["pending"], Value::from(1), "no sync ran under the held lock: {cp}");
    assert!(cp.get("syncError").is_none(), "contention is not a failed sync: {cp}");
}
