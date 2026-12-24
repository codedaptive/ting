// codechi:test zit
use std::fs;

use ::index::new_index_result;
use ::repo_state::git::temp_dir;

use super::build_failure::BuildFailure;
use super::rebuild_beside::rebuild_beside;

#[derive(Clone, Copy)]
enum Build {
    Fails,
    LeavesLog,
}

#[test]
fn a_failed_rebuild_beside_discards_the_old_index() {
    for (row, build) in [("failure", Build::Fails), ("log-left-beside", Build::LeavesLog)] {
        let dir = temp_dir(&format!("rebuild-beside-{row}"));
        let db = dir.join("ccting.db");
        fs::write(&db, "old").unwrap();
        for name in ["ccting.db-wal", "ccting.db-shm", "ccting-search-delta.db"] {
            fs::write(dir.join(name), "old").unwrap();
        }
        let outcome = rebuild_beside(&db, |at| {
            if let Build::Fails = build {
                return Err(BuildFailure { message: "build failed".into(), warnings: Vec::new() });
            }
            fs::write(at.with_file_name("ccting.db-wal"), "pages").unwrap();
            fs::write(at, "new").unwrap();
            fs::write(at.with_file_name("ccting-search.db"), "new-search").unwrap();
            Ok(new_index_result(0, 0.0))
        });
        assert!(outcome.is_err(), "{row}");
        assert!(!db.exists(), "{row}");
        assert!(!dir.join("ccting-search.db").exists(), "{row}");
        for name in ["ccting.db-wal", "ccting.db-shm", "ccting-search-delta.db"] {
            assert!(!dir.join(name).exists(), "{row} {name}");
        }
        assert!(!dir.join("rebuild").exists(), "{row}");
    }
}
