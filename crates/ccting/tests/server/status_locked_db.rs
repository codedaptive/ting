// codechi:test zit
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use ::host_lock::writer::{read_index_identity_at_database, release_writer_lock_at_path, try_acquire_writer_lock_at_path_in, WriterAcquire};
use ::index::{build_project_index, IndexOptions};
use ::store::location::{database_path, DEFAULT_INDEX_DIR, WRITER_LOCK_FILE};
use serde_json::{json, Value};

use crate::cli_server::Server;
use crate::fixture::{init_repo, TempDir};
use crate::process_slot::process_slot;

struct Fixture {
    temp: TempDir,
    root: PathBuf,
    locks: Vec<PathBuf>,
}

impl Fixture {
    fn new() -> Self {
        assert!(std::env::var_os("CCTING_DIR").is_none());
        let temp = TempDir::new("status-locked-db");
        let root = init_repo(&temp.path.join("repo"));
        std::fs::write(root.join(".gitignore"), ".custom/\n").unwrap();
        build(&root);
        std::fs::rename(root.join(DEFAULT_INDEX_DIR), root.join(".custom")).unwrap();
        build(&root);
        let locks = [".custom", DEFAULT_INDEX_DIR].iter().map(|folder| hold(&root, folder)).collect();
        Self { temp, root, locks }
    }

    fn start(&self) -> Server {
        let server = Server::outside_root();
        let output = server.command(&self.temp.path)
            .env_remove("CCTING_DIR")
            .args(["status", "-j"])
            .output().unwrap();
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

fn hold(root: &Path, folder: &str) -> PathBuf {
    let db = root.join(folder).join(database_path(root).file_name().unwrap());
    let lock = db.with_file_name(WRITER_LOCK_FILE);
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

#[test]
fn zit_status_on_a_locked_database_names_the_unread_parts() {
    let _slot = process_slot(false);
    for args in [&["status"][..], &["status", "-j"][..]] {
        let fixture = Fixture::new();
        let server = fixture.start();
        let exclusive = rusqlite::Connection::open(fixture.root.join(".custom/ccting.db")).unwrap();
        exclusive.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE;").unwrap();
        let output = server.command(&fixture.root)
            .env("CCTING_DIR", ".custom")
            .env("CCTING_ASCII", "1")
            .env("NO_COLOR", "1")
            .args(args)
            .output().unwrap();
        drop(exclusive);
        assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        if args.len() == 1 {
            let text = String::from_utf8(output.stdout).unwrap();
            assert!(text.contains("Index:   unknown, built with unknown (extraction unknown)"), "{text}");
            assert!(text.contains("Not read in time: counts"), "{text}");
            assert!(!text.contains("index format and state"), "{text}");
            assert!(!text.contains("layer states"), "{text}");
        } else {
            let status: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert!(status["notReadInTime"].as_array().is_some_and(|keys| keys.contains(&json!("fileCount"))), "{status}");
            assert!(status["index"].is_object(), "{status}");
            let unread = status["notReadInTime"].as_array().unwrap();
            for key in ["index", "indexState", "builtWithVersion", "builtWithExtractionVersion", "state"] {
                assert!(!unread.iter().any(|part| part == key), "{key}: {status}");
            }
        }
    }
}
