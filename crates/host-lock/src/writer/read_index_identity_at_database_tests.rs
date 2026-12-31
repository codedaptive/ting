// codechi:test rit
#![cfg(unix)]

use super::read_index_identity;
use super::read_index_identity_at_database;
use super::test_project::project;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

fn id_of(path: &Path) -> String {
    let meta = std::fs::metadata(path).unwrap();
    format!("{}:{}", meta.dev(), meta.ino())
}

fn selected(root: &Path) -> PathBuf {
    let db = root.join("data/index.db");
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, "db").unwrap();
    db
}

#[test]
fn selected_db_reads_the_given_database_and_its_folder() {
    let (_tmp, root) = project("selected-identity-read", "p");
    let db = selected(&root);
    let id = read_index_identity_at_database(&db).unwrap();
    assert_eq!(id.dir_id, id_of(db.parent().unwrap()));
    assert_eq!(id.db_id, id_of(&db));
    assert_eq!(id.db_links, 1);
    assert_ne!(id.dir_id, read_index_identity(&root).unwrap().dir_id);
}

#[test]
fn selected_db_counts_the_hard_links_of_its_database() {
    let (tmp, root) = project("selected-identity-links", "p");
    let db = selected(&root);
    let before = read_index_identity_at_database(&db).unwrap();
    std::fs::hard_link(&db, tmp.join("second-name")).unwrap();
    let after = read_index_identity_at_database(&db).unwrap();
    assert_eq!(after.db_links, 2);
    assert_eq!(after.db_id, before.db_id);
    assert_eq!(after.dir_id, before.dir_id);
}

#[test]
fn selected_db_is_none_when_its_database_or_folder_is_missing_even_with_a_default_index() {
    let (_tmp, root) = project("selected-identity-missing", "p");
    assert!(read_index_identity(&root).is_some());
    assert_eq!(read_index_identity_at_database(&root.join("data/index.db")), None);
    std::fs::create_dir_all(root.join("data")).unwrap();
    assert_eq!(read_index_identity_at_database(&root.join("data/index.db")), None);
}

#[test]
fn selected_db_identifies_a_file_without_checking_it_is_a_database() {
    let (_tmp, root) = project("selected-identity-policy", "p");
    let db = root.join("data/index.db");
    std::fs::create_dir_all(root.join("data")).unwrap();
    std::fs::write(&db, "not a database").unwrap();
    assert!(read_index_identity_at_database(&db).is_some());
}
