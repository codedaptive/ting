// codechi:test rit
//! Tests of `clean_up_seed_files`: unit cases.

use std::path::Path;

use ::search::search::corpus::search_sidecar_path;
use repo_state::git::temp_dir;
use store::location::{database_path, index_dir, DATABASE_FILENAME};
use super::{clean_up_seed_files::clean_up_seed_files, seed_files::SeedFiles, OwnFile};

#[test]
fn s124_cleanup_removes_owned_files_and_keeps_foreign_files() {
    let root = temp_dir("seed-cleanup");
    let dir = index_dir(&root);
    std::fs::create_dir(&dir).unwrap();
    let db = database_path(&root);
    let staged = dir.join("stage");
    let wal = dir.join(format!("{DATABASE_FILENAME}-wal"));
    let ignore = dir.join(".gitignore");
    for path in [&staged, &wal, &ignore, &dir.join("foreign")] {
        std::fs::write(path, b"owned or foreign").unwrap();
    }
    std::fs::write(dir.join("stage-wal"), b"stage wal").unwrap();
    let mut files = SeedFiles {
        counts_filled: None,
        target: root.to_path_buf(),dir: dir.clone(), db, staged: staged.clone(),
        gitignore: OwnFile::read(&ignore), wal: OwnFile::read(&wal), staged_search: Vec::new(),
        installed_search: Vec::new(), cleaned: false,
    };
    clean_up_seed_files(&mut files, true);
    assert!(!staged.exists());
    assert!(!dir.join("stage-wal").exists());
    assert!(!wal.exists());
    assert!(!ignore.exists());
    assert_eq!(std::fs::read(dir.join("foreign")).unwrap(), b"owned or foreign");
}

#[test]
fn s124_cleanup_keeps_unowned_gitignore_and_wal() {
    let root = temp_dir("seed-cleanup-foreign");
    let dir = index_dir(&root);
    std::fs::create_dir(&dir).unwrap();
    let wal = dir.join(format!("{DATABASE_FILENAME}-wal"));
    let ignore = dir.join(".gitignore");
    std::fs::write(&wal, b"foreign wal").unwrap();
    std::fs::write(&ignore, b"user ignore").unwrap();
    let mut files = SeedFiles {
        counts_filled: None,
        target: root.to_path_buf(),dir: dir.clone(), db: database_path(&root),
        staged: dir.join("stage"), gitignore: None, wal: None, staged_search: Vec::new(), installed_search: Vec::new(),
        cleaned: false,
    };
    clean_up_seed_files(&mut files, true);
    assert_eq!(std::fs::read(wal).unwrap(), b"foreign wal");
    assert_eq!(std::fs::read(ignore).unwrap(), b"user ignore");
}

/// The search sidecar's file name beside a database, as search names it.
fn sidecar_name() -> String {
    let sidecar = search_sidecar_path(&Path::new("data").join(DATABASE_FILENAME));
    sidecar.file_name().unwrap().to_str().unwrap().to_string()
}

#[test]
fn cleanup_removes_staged_sidecar_copies_always_and_installed_ones_only_without_a_database() {
    let name = sidecar_name();
    for (database_present, installed_kept) in [(false, false), (true, true)] {
        let root = temp_dir(&format!("seed-cleanup-sidecar-{database_present}"));
        let dir = index_dir(&root);
        std::fs::create_dir(&dir).unwrap();
        let db = database_path(&root);
        if database_present {
            std::fs::write(&db, b"another seed's database").unwrap();
        }
        let staged_copy = dir.join("stage-search.db");
        let installed = dir.join(&name);
        for path in [&staged_copy, &installed] {
            std::fs::write(path, b"sidecar").unwrap();
        }
        let mut files = SeedFiles {
            counts_filled: None,
            target: root.to_path_buf(),dir: dir.clone(), db,
            staged: dir.join("stage"), gitignore: None, wal: None,
            staged_search: vec![(staged_copy.clone(), name.clone())],
            installed_search: vec![installed.clone()], cleaned: false,
        };
        clean_up_seed_files(&mut files, true);
        assert!(!staged_copy.exists(), "database present {database_present}: the staged copy goes");
        assert_eq!(installed.exists(), installed_kept, "database present {database_present}: the installed sidecar");
    }
}
