// codechi:test zit
use std::fs;

use ::index::new_index_result;
use ::repo_state::git::temp_dir;

use super::build_failure::BuildFailure;
use super::rebuild_beside::rebuild_beside;

#[derive(Clone, Copy)]
enum Build {
    Writes,
    Fails,
    LeavesLog,
}

#[test]
fn a_rebuild_beside_replaces_the_old_index_only_once_its_build_is_installed() {
    for (row, leftover, build, ok, db_text, search_text, old_files_left) in [
        ("success", false, Build::Writes, true, Some("new"), Some("new-search"), false),
        ("failure", false, Build::Fails, false, None, None, false),
        ("crash-leftover", true, Build::Writes, true, Some("new"), Some("new-search"), false),
        ("log-left-beside", false, Build::LeavesLog, false, None, None, false),
    ] {
        let dir = temp_dir(&format!("rebuild-beside-{row}"));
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
        let outcome = rebuild_beside(&db, |at| {
            saw_stale = Some(at.with_file_name("stale").exists());
            if let Build::Fails = build {
                return Err(BuildFailure { message: "build failed".into(), warnings: Vec::new() });
            }
            if let Build::LeavesLog = build {
                fs::write(at.with_file_name("ccting.db-wal"), "pages").unwrap();
            }
            fs::write(at, "new").unwrap();
            fs::write(at.with_file_name("ccting-search.db"), "new-search").unwrap();
            fs::write(at.with_file_name("ccting.db-shm"), "index").unwrap();
            Ok(new_index_result(0, 0.0))
        });
        assert_eq!(outcome.is_ok(), ok, "{row}");
        assert_eq!(saw_stale, Some(false), "{row}");
        assert_eq!(fs::read_to_string(&db).ok().as_deref(), db_text, "{row}");
        assert_eq!(fs::read_to_string(dir.join("ccting-search.db")).ok().as_deref(), search_text, "{row}");
        for name in ["ccting.db-wal", "ccting.db-shm", "ccting-search-delta.db"] {
            assert_eq!(dir.join(name).exists(), old_files_left, "{row} {name}");
        }
        assert!(!dir.join("rebuild").exists(), "{row}");
    }
}
