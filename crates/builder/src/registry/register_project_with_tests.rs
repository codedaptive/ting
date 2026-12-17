// codechi:test rit
//! Integration test of `register_project_with`: real record, layer and index files, and the real drop.

use super::root_string::root_string;
use super::{layer_path, record_path, register_project_with, ProjectKind, RegisterOptions};
use host_lock::writer::{release_writer_lock, try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};
use repo_state::git::temp_dir;
use std::cell::Cell;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use store::location::database_path;

mod integration {
    use super::*;

    struct Row {
        name: &'static str,
        kind: ProjectKind,
        registered_before: bool,
        hold_writer: bool,
        error: Option<ErrorKind>,
        discards: usize,
        written: bool,
        index_left: bool,
    }

    #[test]
    fn register_project_with_drops_a_replaced_index_once() {
        let rows = [
            Row {
                name: "a first overlay layer",
                kind: ProjectKind::Overlay,
                registered_before: false,
                hold_writer: false,
                error: None,
                discards: 1,
                written: true,
                index_left: false,
            },
            Row {
                name: "the same overlay layer again",
                kind: ProjectKind::Overlay,
                registered_before: true,
                hold_writer: false,
                error: None,
                discards: 0,
                written: true,
                index_left: true,
            },
            Row {
                name: "a first index layer on an unseeded record",
                kind: ProjectKind::Index,
                registered_before: false,
                hold_writer: false,
                error: None,
                discards: 0,
                written: true,
                index_left: true,
            },
            Row {
                name: "a first overlay layer while this process holds writer.pid",
                kind: ProjectKind::Overlay,
                registered_before: false,
                hold_writer: true,
                error: Some(ErrorKind::WouldBlock),
                discards: 1,
                written: false,
                index_left: true,
            },
        ];
        for row in rows {
            let state = temp_dir("register-with-state");
            let tree = temp_dir("register-with-root");
            let root = tree.join("root");
            fs::create_dir_all(&root).unwrap();
            let opts = RegisterOptions {
                base: Some(tree.join("base").to_string_lossy().into_owned()),
                kind: Some(row.kind),
                ..RegisterOptions::default()
            };
            let db = database_path(&root);
            fs::create_dir_all(db.parent().unwrap()).unwrap();
            fs::write(&db, "index").unwrap();
            if row.registered_before {
                register_project_with(&state, &root, &opts, &|root| crate::seed::discard_replaced_index(root, None))
                    .unwrap();
                fs::create_dir_all(db.parent().unwrap()).unwrap();
                fs::write(&db, "index").unwrap();
            }
            if row.hold_writer {
                let taken = try_acquire_writer_lock(&root, "test", WRITER_LOCK_FILE).unwrap();
                assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{}: writer lock taken", row.name);
            }
            let calls = Cell::new(0);
            let discard = |root: &Path| {
                calls.set(calls.get() + 1);
                crate::seed::discard_replaced_index(root, None)
            };
            let result = register_project_with(&state, &root, &opts, &discard);
            if row.hold_writer {
                release_writer_lock(&root, WRITER_LOCK_FILE);
            }
            let canonical = root_string(&root);
            assert_eq!(result.as_ref().err().map(|err| err.kind()), row.error, "{}: error", row.name);
            assert_eq!(calls.get(), row.discards, "{}: discard calls", row.name);
            assert_eq!(layer_path(&state, &canonical).exists(), row.written, "{}: layer file", row.name);
            assert_eq!(record_path(&state, &canonical).exists(), row.written, "{}: record file", row.name);
            assert_eq!(db.exists(), row.index_left, "{}: index file", row.name);
        }
    }
}
