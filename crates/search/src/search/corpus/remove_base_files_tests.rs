// codechi:test rit
use super::base_path::base_path;
use super::remove_base_files::remove_base_files;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;

fn touch(path: &std::path::Path) {
    std::fs::write(path, b"x").unwrap();
}

fn names(dir: &TempDir) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&dir.path)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn every_other_generation_and_its_wal_files_go_and_other_files_stay() {
    let dir = TempDir::new("remove-base");
    let sidecar = dir.join("ccting-search.db");
    touch(&sidecar);
    touch(&dir.join(DATABASE_FILENAME));
    for generation in [1, 2, 12] {
        let base = base_path(&sidecar, generation);
        touch(&base);
        touch(&base.with_file_name(format!("ccting-search-base-{generation}.db-wal")));
    }
    touch(&dir.join("ccting-search-base-3.db.tmp"));
    remove_base_files(&sidecar, Some(2));
    assert_eq!(
        names(&dir),
        [
            "ccting-search-base-2.db",
            "ccting-search-base-2.db-wal",
            "ccting-search.db",
            DATABASE_FILENAME
        ]
    );
    remove_base_files(&sidecar, None);
    assert_eq!(names(&dir), ["ccting-search.db", DATABASE_FILENAME]);
}

#[test]
fn a_missing_folder_removes_nothing() {
    let dir = TempDir::new("remove-base-missing");
    remove_base_files(&dir.join("gone/ccting-search.db"), None);
}
