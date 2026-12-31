// codechi:test rit
//! Tests of `release_vanished_roots`: real folders and database files in a temp folder, a recording release.

use std::cell::RefCell;
use std::fs;
use std::path::Path;

use ::repo_state::git::temp_dir;
use ::store::location::database_path;

use super::release_vanished_roots::release_vanished_roots;
use super::super::builder_test_support::default_key;

struct Row {
    name: &'static str,
    /// The root folder exists.
    folder: bool,
    /// A file stands at the root's database path.
    database: bool,
    released: bool,
}

const ROWS: &[Row] = &[
    Row { name: "folder gone", folder: false, database: false, released: true },
    Row { name: "database gone", folder: true, database: false, released: true },
    Row { name: "index present", folder: true, database: true, released: false },
];

#[test]
fn release_vanished_roots_rows() {
    for row in ROWS {
        let tree = temp_dir("release-vanished");
        let root = tree.join("root");
        if row.folder {
            fs::create_dir_all(&root).unwrap();
        }
        if row.database {
            let db = database_path(&root);
            fs::create_dir_all(db.parent().unwrap()).unwrap();
            fs::write(&db, b"").unwrap();
        }
        let key = default_key(root.to_string_lossy());
        let calls = RefCell::new(Vec::new());
        let held = [(key.clone(), database_path(&root))];
        let returned = release_vanished_roots(&held, &|r| calls.borrow_mut().push(r.clone()));
        let want = if row.released { vec![key.clone()] } else { vec![] };
        assert_eq!(returned, want, "{}: returned", row.name);
        assert_eq!(*calls.borrow(), want, "{}: released", row.name);
        assert_eq!(Path::new(&key.root).exists(), row.folder, "{}: nothing deleted", row.name);
        assert_eq!(database_path(&root).exists(), row.database, "{}: nothing deleted", row.name);
    }
}
