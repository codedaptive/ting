// codechi:test zit
use std::fs;

use ::repo_state::git::temp_dir;

use super::build_beside::build_beside;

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
        assert_eq!(saw_stale, Some(false), "{row}");
        assert_eq!(fs::read_to_string(&db).ok().as_deref(), Some(db_text), "{row}");
        assert_eq!(fs::read_to_string(dir.join("ccting-search.db")).ok().as_deref(), search_text, "{row}");
        for name in ["ccting.db-wal", "ccting.db-shm", "ccting-search-delta.db"] {
            assert_eq!(dir.join(name).exists(), old_files_left, "{row} {name}");
        }
        assert!(!dir.join("rebuild").exists(), "{row}");
    }
}
