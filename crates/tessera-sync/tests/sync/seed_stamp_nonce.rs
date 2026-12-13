//! A stamped seed nonce and the copied-in mark reach the main database file alone, through the stamp's checkpoint.

use ::builder_seed::stamp_seed_nonce;
use ::store_location::database_path;
use ::store_handle::Store;

use crate::support::temp_tree;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_s124_stamp_writes_lowercase_hex_nonce_and_replaces_it", move || {
        let tree = temp_tree("nonce-stamp");
        let db = database_path(&tree.root);
        let store = Store::open_writer(&db).unwrap();
        store.set_metadata("fixture", "value", 1).unwrap();
        drop(store);
        // A second connection, idle after one finished read: the read opens its WAL and SHARED lock, so no close below is
        // the file's last and nothing checkpoints on close; only the stamp's TRUNCATE checkpoint moves its rows.
        let keeper = rusqlite::Connection::open(&db).unwrap();
        keeper.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get::<_, i64>(0)).unwrap();
        let first = stamp_seed_nonce(&db).unwrap();
        assert_eq!(first.len(), 32);
        assert!(first.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        let store = Store::open_writer(&db).unwrap();
        assert_eq!(store.metadata("seed_nonce").unwrap(), Some(first.clone()));
        assert!(store.copied_in().unwrap());
        drop(store);
        // The main file alone, without its -wal, carries both rows: a seed links only that file into place.
        let alone_tree = temp_tree("nonce-main-alone");
        let alone = alone_tree.root.join("alone.db");
        std::fs::copy(&db, &alone).unwrap();
        let store = Store::open_writer(&alone).unwrap();
        assert_eq!(store.metadata("seed_nonce").unwrap(), Some(first.clone()));
        assert!(store.copied_in().unwrap());
        drop(store);
        drop(keeper);
        let second = stamp_seed_nonce(&db).unwrap();
        assert_eq!(second.len(), 32);
        assert!(second.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        assert_ne!(first, second);
        let store = Store::open_writer(&db).unwrap();
        assert_eq!(store.metadata("seed_nonce").unwrap(), Some(second));
    });
}
