// codechi:test zit
use crate::temp_dir::TempDir;
use rusqlite::Connection;
use store::Store;

#[test]
fn recorded_format() {
    let dir = TempDir::new("recorded-format");
    let mut failures = Vec::new();
    for (name, expected) in [
        ("current", Some(::store::schema::STORE_SCHEMA_VERSION)),
        ("closed WAL", Some(::store::schema::STORE_SCHEMA_VERSION)),
        ("current, writer open", Some(::store::schema::STORE_SCHEMA_VERSION)),
        ("older", Some(14)),
        ("newer", Some(::store::schema::STORE_SCHEMA_VERSION + 1)),
        ("missing", None),
        ("empty", None),
        ("not a database", None),
        ("busy", None),
    ] {
        let path = dir.join(&format!("{name}.db"));
        let wal = dir.join(&format!("{name}.db-wal"));
        let shm = dir.join(&format!("{name}.db-shm"));
        let writer = if name == "current, writer open" {
            Some(Store::open_writer(&path).unwrap())
        } else {
            None
        };
        match name {
            "missing" | "current, writer open" => {}
            "empty" => std::fs::write(&path, []).unwrap(),
            "not a database" => std::fs::write(&path, vec![b'x'; 4096]).unwrap(),
            "closed WAL" => drop(Store::open_writer(&path).unwrap()),
            _ => {
                drop(Store::open_writer(&path).unwrap());
                let connection = Connection::open(&path).unwrap();
                connection.execute_batch("PRAGMA journal_mode=DELETE").unwrap();
                if name == "older" || name == "newer" {
                    assert_eq!(
                        connection.execute(
                            "UPDATE _storagekit_migrations SET version = ?1 WHERE kit_id = 'tessera.store'",
                            [expected.unwrap()],
                        ).unwrap(),
                        1,
                        "fixture {name}"
                    );
                }
            }
        }
        let snapshot = || [&path, &wal, &shm].map(|file| {
            if name == "closed WAL" && file != &path {
                return None;
            }
            std::fs::metadata(file).ok().map(|metadata| {
                (std::fs::read(file).unwrap(), metadata.modified().unwrap())
            })
        });
        let before = snapshot();
        if name == "current, writer open" {
            assert!(before.iter().all(Option::is_some), "fixture {name}: database, WAL and SHM");
        } else {
            assert!(!wal.exists() && !shm.exists(), "fixture {name}: WAL or SHM exists");
            if name == "closed WAL" {
                assert_eq!(&before[0].as_ref().unwrap().0[18..20], &[2, 2], "fixture {name}");
            } else if !["missing", "empty", "not a database"].contains(&name) {
                assert_eq!(&before[0].as_ref().unwrap().0[18..20], &[1, 1], "fixture {name}");
            }
        }
        let lock = if name == "busy" {
            let connection = Connection::open(&path).unwrap();
            connection.execute_batch("BEGIN EXCLUSIVE").unwrap();
            Some(connection)
        } else {
            None
        };
        let actual = Store::recorded_format(&path);
        let after = snapshot();
        let unchanged = if name == "closed WAL" {
            after[0].as_ref().map(|file| &file.0) == before[0].as_ref().map(|file| &file.0)
        } else {
            after == before
        };
        let wal_len = if name == "closed WAL" && wal.exists() {
            Some(std::fs::metadata(&wal).unwrap().len())
        } else {
            None
        };
        let sidecars_invalid = if name == "closed WAL" {
            wal_len.is_some_and(|len| len != 0)
        } else {
            writer.is_none() && (wal.exists() || shm.exists())
        };
        if actual != expected || !unchanged || sidecars_invalid {
            failures.push((name, expected, actual, unchanged, wal.exists(), if name == "closed WAL" { None } else { Some(shm.exists()) }, wal_len));
        }
        drop(lock);
        drop(writer);
    }
    assert!(failures.is_empty(), "(row, expected, actual, files unchanged, wal exists, shm exists, wal length): {failures:?}");
}
