// codechi:test zit
use std::path::Path;

use ::builder::{IndexRemoval, KeptIndexEntry, KeptIndexReason};
use ::store::{location::database_path, schema::STORE_KIT_ID, Store};

use crate::builder_process_support::{client_options, index, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, temp_tree, write};
use crate::test_client::TestClient;

fn client(state: &Path) -> TestClient {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    TestClient::start(options)
}

#[test]
fn zit_uninit_leaves_an_ancestor_index_untouched() {
    let tree = temp_tree("uninit-ancestor");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn ancestor() {}\n");
    git(&repo, &["init", "-q"]);
    index(&repo);
    let nested = repo.join("nested");
    write(&nested, "src/b.rs", "pub fn nested() {}\n");
    git(&nested, &["init", "-q"]);
    index(&nested);
    let folder = repo.join(".ccting");
    let db = database_path(&repo);
    let entries = || {
        let mut names: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name()).collect();
        names.sort();
        names
    };
    let before_entries = entries();
    let before_bytes = std::fs::read(&db).unwrap();
    let before_mtime = std::fs::metadata(&db).unwrap().modified().unwrap();
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(nested.to_str().unwrap(), None).unwrap();
    assert_eq!(answer, IndexRemoval { removed: true, kept: vec![] });
    assert!(!nested.join(".ccting").exists());
    assert_eq!(entries(), before_entries);
    assert_eq!(std::fs::read(&db).unwrap(), before_bytes);
    assert_eq!(std::fs::metadata(&db).unwrap().modified().unwrap(), before_mtime);
}

#[test]
fn zit_uninit_keeps_and_names_a_foreign_entry() {
    let tree = temp_tree("uninit-foreign-entry");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    write(&repo, ".ccting/notes.txt", "mine");
    let notes = std::fs::canonicalize(repo.join(".ccting/notes.txt")).unwrap();
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert_eq!(answer, IndexRemoval {
        removed: true,
        kept: vec![KeptIndexEntry { path: notes.to_str().unwrap().into(), reason: KeptIndexReason::Foreign }],
    });
    assert_eq!(std::fs::read_to_string(notes).unwrap(), "mine");
    assert!(!database_path(&repo).exists());
    assert!(repo.join(".ccting").is_dir());
}

#[test]
fn zit_uninit_keeps_a_foreign_file_in_rebuild() {
    let tree = temp_tree("uninit-foreign-rebuild");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    write(&repo, ".ccting/rebuild/notes.txt", "foreign");
    write(&repo, ".ccting/rebuild/ccting.db", "");
    std::fs::write(repo.join(".ccting/rebuild/ccting-own-3.db"), vec![b'x'; 100]).unwrap();
    let foreign = std::fs::canonicalize(repo.join(".ccting/rebuild/ccting-own-3.db")).unwrap();
    let notes = std::fs::canonicalize(repo.join(".ccting/rebuild/notes.txt")).unwrap();
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert_eq!(answer, IndexRemoval {
        removed: true,
        kept: vec![
            KeptIndexEntry { path: foreign.to_str().unwrap().into(), reason: KeptIndexReason::Foreign },
            KeptIndexEntry { path: notes.to_str().unwrap().into(), reason: KeptIndexReason::Foreign },
        ],
    });
    assert_eq!(std::fs::read(&foreign).unwrap(), vec![b'x'; 100]);
    assert_eq!(std::fs::read_to_string(notes).unwrap(), "foreign");
    assert!(!repo.join(".ccting/rebuild/ccting.db").exists());
    assert!(repo.join(".ccting/rebuild").is_dir());
}

#[test]
fn zit_uninit_beside_build_keeps_a_foreign_rebuild_file() {
    let tree = temp_tree("uninit-beside-foreign");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let db = database_path(&repo);
    let connection = rusqlite::Connection::open(&db).unwrap();
    assert_eq!(connection.execute(
        "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
        rusqlite::params![10, STORE_KIT_ID],
    ).unwrap(), 1);
    drop(connection);
    write(&repo, ".ccting/rebuild/notes.txt", "foreign");
    write(&repo, ".ccting/notes.txt", "mine");
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().index_in(repo.to_str().unwrap(), None, false).unwrap();
    assert!(answer.success, "{answer:?}");
    assert_eq!(std::fs::read_to_string(repo.join(".ccting/rebuild/notes.txt")).unwrap(), "foreign");
    assert_eq!(std::fs::read_to_string(repo.join(".ccting/notes.txt")).unwrap(), "mine");
    let store = Store::open_reader(&db).unwrap();
    assert!(store.file_by_path("src/a.rs").unwrap().is_some());
}

#[test]
fn zit_uninit_never_deletes_a_foreign_ccting_db() {
    let tree = temp_tree("uninit-foreign-db");
    let repo = tree.root.join("repo");
    write(&repo, ".ccting/ccting.db", &"x".repeat(100));
    let db = std::fs::canonicalize(database_path(&repo)).unwrap();
    let guard = client(&tree.root.join("state"));

    let removal = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert_eq!(std::fs::read(&db).unwrap(), vec![b'x'; 100]);
    assert!(removal.kept.contains(&KeptIndexEntry {
        path: db.to_str().unwrap().into(),
        reason: KeptIndexReason::Foreign,
    }), "{removal:?}");
}
