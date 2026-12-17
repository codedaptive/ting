// codechi:test rit
//! Tests of `stage_search_sidecar`: unit cases.

use std::path::Path;

use ::search::search::corpus::search_sidecar_path;
use repo_state::git::temp_dir;
use store::location::DATABASE_FILENAME;

use super::stage_search_sidecar::stage_search_sidecar;

/// The search sidecar's file name and stem beside a database, as search names them.
fn sidecar_name_and_stem() -> (String, String) {
    let sidecar = search_sidecar_path(&Path::new("data").join(DATABASE_FILENAME));
    let name = sidecar.file_name().unwrap().to_str().unwrap().to_string();
    let stem = sidecar.file_stem().unwrap().to_str().unwrap().to_string();
    (name, stem)
}

#[test]
fn stage_search_sidecar_stages_every_sidecar_file_or_none() {
    let (name, stem) = sidecar_name_and_stem();
    let (delta, base) = (format!("{stem}-delta.db"), format!("{stem}-base-3.db"));
    let sidecar = vec![
        (name.clone(), "main"),
        (delta.clone(), "delta"),
        (base.clone(), "base"),
        (format!("{name}-shm"), "shm"),
        (DATABASE_FILENAME.to_string(), "database"),
    ];
    let all_staged = vec![
        ("stage-search-base-3.db", base, "base"),
        ("stage-search-delta.db", delta.clone(), "delta"),
        ("stage-search.db", name.clone(), "main"),
    ];
    let cases: [(&str, Vec<(String, &str)>, Vec<(String, &str)>, Vec<(&str, String, &str)>); 4] = [
        ("absent WALs", sidecar.clone(), vec![], all_staged.clone()),
        ("empty WALs", sidecar.clone(), vec![(format!("{name}-wal"), ""), (format!("{delta}-wal"), "")], all_staged),
        ("one WAL with frames", sidecar, vec![(format!("{delta}-wal"), "frames")], vec![]),
        ("no sidecar", vec![(DATABASE_FILENAME.to_string(), "database")], vec![], vec![]),
    ];
    for (case, files, wals, expected) in cases {
        let root = temp_dir(&format!("stage-search-sidecar-{}", case.replace(' ', "-")));
        let source = root.join("source");
        let target = root.join("target");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        for (name, body) in files.iter().chain(wals.iter()) {
            std::fs::write(source.join(name), body).unwrap();
        }
        let staged = stage_search_sidecar(&source.join(DATABASE_FILENAME), &target.join("stage"));
        let want: Vec<_> = expected.iter().map(|(copy, name, _)| (target.join(copy), name.clone())).collect();
        assert_eq!(staged, want, "{case}");
        let mut left: Vec<_> =
            std::fs::read_dir(&target).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        let want_left: Vec<_> = expected.iter().map(|(copy, _, _)| copy.to_string()).collect();
        assert_eq!(left, want_left, "{case}: what is left in the target");
        for (copy, _, body) in &expected {
            assert_eq!(std::fs::read_to_string(target.join(copy)).unwrap(), *body, "{case}: {copy}");
        }
    }
}
