// codechi:test rit
//! Tests of `read_seed_nonce` on roots with no store to read: temp folders, no database opened.

use std::path::Path;

use repo_state::git::temp_dir;
use store::location::database_path;

use super::read_seed_nonce;

#[test]
fn zut_read_seed_nonce_is_none_without_a_store() {
    let rows: [(&str, fn(&Path)); 3] = [
        ("no index folder", |_| {}),
        ("index folder with no database file", |root| {
            std::fs::create_dir_all(database_path(root).parent().unwrap()).unwrap()
        }),
        ("database path is a directory", |root| std::fs::create_dir_all(database_path(root)).unwrap()),
    ];
    let mut failed = Vec::new();
    for (row, (name, setup)) in rows.into_iter().enumerate() {
        let root = temp_dir(&format!("read-seed-nonce-{row}"));
        setup(&root);
        let got = read_seed_nonce(&root, None);
        if got.is_some() {
            failed.push(format!("{name}: expected None, got {got:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
