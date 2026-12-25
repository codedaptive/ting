// codechi:test zit
mod integration {
use std::fs;

use ::repo_state::git::temp_dir;

use super::super::build_beside::build_beside;

#[derive(Clone, Copy)]
enum Build {
    Writes,
    Fails,
    LeavesLog,
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Built,
    BuildError,
    FailError,
}

#[test]
fn a_build_beside_installs_over_the_old_index_only_once_its_build_succeeds() {
    for (row, leftover, build, expected, db_text, search_text, old_files_left) in [
        ("success", false, Build::Writes, Outcome::Built, "new", Some("new-search"), false),
        ("crash-leftover", true, Build::Writes, Outcome::Built, "new", Some("new-search"), false),
        ("build-fails", false, Build::Fails, Outcome::BuildError, "old", None, true),
        ("log-left-beside", false, Build::LeavesLog, Outcome::FailError, "old", None, true),
    ] {
        let dir = temp_dir(&format!("build-beside-{row}"));
        let db = dir.join("ccting.db");
        fs::write(&db, "old").unwrap();
        for name in ["ccting.db-wal", "ccting.db-shm", "ccting-search-delta.db"] {
            fs::write(dir.join(name), "old").unwrap();
        }
        if leftover {
            fs::create_dir_all(dir.join("rebuild")).unwrap();
            fs::write(dir.join("rebuild").join("stale"), "crashed").unwrap();
        }
        let mut saw_stale = None;
        let outcome = build_beside(
            &db,
            |at| {
                saw_stale = Some(at.with_file_name("stale").exists());
                if let Build::Fails = build {
                    return Err("build failed".to_string());
                }
                if let Build::LeavesLog = build {
                    fs::write(at.with_file_name("ccting.db-wal"), "pages").unwrap();
                }
                fs::write(at, "new").unwrap();
                fs::write(at.with_file_name("ccting-search.db"), "new-search").unwrap();
                fs::write(at.with_file_name("ccting.db-shm"), "index").unwrap();
                Ok("built")
            },
            |error| error.to_string(),
        );
        let got = match outcome {
            Ok("built") => Outcome::Built,
            Err(message) if message == "build failed" => Outcome::BuildError,
            Err(_) => Outcome::FailError,
            Ok(other) => panic!("{row}: unexpected value {other}"),
        };
        assert_eq!(got, expected, "{row}");
        assert_eq!(saw_stale, Some(leftover), "{row}");
        assert_eq!(fs::read_to_string(&db).ok().as_deref(), Some(db_text), "{row}");
        assert_eq!(fs::read_to_string(dir.join("ccting-search.db")).ok().as_deref(), search_text, "{row}");
        for name in ["ccting.db-wal", "ccting.db-shm", "ccting-search-delta.db"] {
            assert_eq!(dir.join(name).exists(), old_files_left, "{row} {name}");
        }
        assert_eq!(dir.join("rebuild").exists(), leftover, "{row}");
    }
}

#[test]
fn build_beside_keeps_foreign_files_and_refuses_to_replace_directories() {
    for blocked in [false, true] {
        let dir = temp_dir(&format!("build-beside-foreign-{blocked}"));
        let db = dir.join("ccting.db");
        fs::write(&db, "old").unwrap();
        fs::write(dir.join("notes.txt"), "original").unwrap();
        fs::create_dir(dir.join("rebuild")).unwrap();
        fs::write(dir.join("rebuild/notes.txt"), "scratch").unwrap();
        if blocked {
            fs::write(dir.join("ccting.db-wal"), "old-wal").unwrap();
            fs::write(dir.join("ccting-search-delta.db"), "old-search").unwrap();
            fs::create_dir(dir.join("ccting-search.db")).unwrap();
            fs::write(dir.join("ccting-search.db/part"), "untouched").unwrap();
        }
        let result = build_beside(&db, |at| {
            fs::write(at, "new").unwrap();
            fs::write(at.with_file_name("ccting-search.db"), "search").unwrap();
            Ok::<_, String>(())
        }, |error| error.to_string());
        if blocked {
            assert!(result.unwrap_err().contains("ccting-search.db"));
            assert_eq!(fs::read_to_string(&db).unwrap(), "old");
            assert_eq!(fs::read_to_string(dir.join("ccting.db-wal")).unwrap(), "old-wal");
            assert_eq!(fs::read_to_string(dir.join("ccting-search-delta.db")).unwrap(), "old-search");
            assert_eq!(fs::read_to_string(dir.join("ccting-search.db/part")).unwrap(), "untouched");
        } else {
            assert_eq!(result, Ok(()));
            assert_eq!(fs::read_to_string(&db).unwrap(), "new");
        }
        assert_eq!(fs::read_to_string(dir.join("notes.txt")).unwrap(), "original");
        assert_eq!(fs::read_to_string(dir.join("rebuild/notes.txt")).unwrap(), "scratch");
    }
}

#[test]
fn build_beside_judges_a_leftover_rebuild_store() {
    for (name, leftover, builds) in
        [("foreign", "foreign", false), ("ting", "ting", true), ("ting-with-wal", "ting-wal", true), ("zero-byte", "", true)]
    {
        let dir = temp_dir(&format!("build-beside-leftover-{name}"));
        let db = dir.join("ccting.db");
        fs::write(&db, "old").unwrap();
        fs::create_dir(dir.join("rebuild")).unwrap();
        let left = dir.join("rebuild/ccting.db");
        match leftover {
            "foreign" => {
                fs::write(&left, vec![b'x'; 100]).unwrap();
                fs::write(dir.join("rebuild/ccting.db-wal"), "foreign log").unwrap();
            }
            "ting" => ::store::Store::open_writer(&left).unwrap().close().unwrap(),
            "ting-wal" => {
                ::store::Store::open_writer(&left).unwrap().close().unwrap();
                fs::write(dir.join("rebuild/ccting.db-wal"), "pending").unwrap();
            }
            _ => fs::write(&left, "").unwrap(),
        }
        let before = fs::read(&left).unwrap();
        let result = build_beside(&db, |at| {
            assert!(!at.exists(), "{name}");
            fs::write(at, "new").unwrap();
            Ok::<_, String>(())
        }, |error| error.to_string());
        if builds {
            assert_eq!(result, Ok(()), "{name}");
            assert!(!dir.join("rebuild").exists(), "{name}");
            assert_eq!(fs::read_to_string(&db).unwrap(), "new", "{name}");
        } else {
            let error = result.unwrap_err();
            assert!(error.contains(&left.display().to_string()), "{name}: {error}");
            let wal = dir.join("rebuild/ccting.db-wal");
            let named = format!("over {}, {}:", left.display(), wal.display());
            assert!(error.contains(&named), "{name}: {error}");
            assert!(error.contains("move or delete"), "{name}: {error}");
            assert_eq!(fs::read_to_string(&wal).unwrap(), "foreign log", "{name}");
            assert_eq!(fs::read(&left).unwrap(), before, "{name}");
            assert_eq!(fs::read_to_string(&db).unwrap(), "old", "{name}");
        }
    }
}
}
