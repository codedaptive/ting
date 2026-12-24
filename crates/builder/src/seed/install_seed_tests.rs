// codechi:test rit
//! Tests of `install_seed`: unit cases at the top level; cases that need a second live process or connection in `mod integration`.

use std::collections::BTreeMap;
use repo_state::git::temp_dir;
use store::{location::{database_path, index_dir}, Store};
use super::{install_seed::install_seed, seed_files::SeedFiles, SeedError};

#[test]
fn rit_s124_install_rejects_existing_index_without_changing_its_files() {
    let root = temp_dir("install-target-taken");
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    store.set_metadata("fixture", "target", 1).unwrap();
    drop(store);
    let dir = index_dir(&root);
    let staged = root.join("stage");
    std::fs::write(&staged, b"staged bytes").unwrap();
    std::fs::write(dir.join("foreign"), b"foreign bytes").unwrap();
    std::fs::write(dir.join(".gitignore"), b"user rules\n").unwrap();
    let snapshot = || -> BTreeMap<_, _> {
        std::fs::read_dir(&dir).unwrap().map(|entry| {
            let entry = entry.unwrap();
            (entry.file_name(), std::fs::read(entry.path()).unwrap())
        }).collect()
    };
    let before = snapshot();
    let mut files = SeedFiles {
        counts_filled: None,
        target: root.to_path_buf(), dir: dir.clone(), db,
        staged, gitignore: None, wal: None, staged_search: Vec::new(), installed_search: Vec::new(), cleaned: false,
    };
    assert_eq!(install_seed(&mut files, None, &|| {}), Err(SeedError::TargetTaken(root.to_path_buf())));
    assert_eq!(snapshot(), before);
}

mod integration {
    use std::path::Path;

    use ::search::search::corpus::search_sidecar_path;
    use host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};
    use repo_state::git::temp_dir;
    use store::location::{database_path, index_dir, DATABASE_FILENAME};
    use store::Store;

    use super::super::install_seed::install_seed;
    use super::super::live_holder::LiveHolder;
    use super::super::seed_files::SeedFiles;
    use super::super::{SeedError, SEED_NONCE_KEY};

    /// A seed of `target` whose staged copy is a closed index database.
    fn seed_files(target: &Path) -> SeedFiles {
        let data = index_dir(target);
        std::fs::create_dir_all(&data).unwrap();
        let staged = data.join(format!("{DATABASE_FILENAME}.seed-1-00.tmp"));
        drop(Store::open_writer(&staged).unwrap());
        SeedFiles {
            counts_filled: None,
            target: target.to_path_buf(),
            dir: data,
            db: database_path(target),
            staged,
            gitignore: None,
            wal: None,
            staged_search: Vec::new(),
            installed_search: Vec::new(),
            cleaned: false,
        }
    }

    /// The search sidecar's file stem beside a database, as search names it.
    fn sidecar_stem() -> String {
        let sidecar = search_sidecar_path(&Path::new("data").join(DATABASE_FILENAME));
        sidecar.file_stem().unwrap().to_str().unwrap().to_string()
    }

    #[test]
    fn rit_a_target_lock_a_live_other_process_holds_is_target_locked_and_installs_nothing() {
        let dir = temp_dir("install-live-other");
        let target = dir.join("target");
        let mut files = seed_files(&target);
        let holder = LiveHolder::start();
        let record = holder.holds_writer_lock(&target);
        assert_eq!(install_seed(&mut files, None, &|| {}), Err(SeedError::TargetLocked(target.clone())));
        assert!(!files.db.exists(), "no database is installed under another holder's lock");
        assert_eq!(std::fs::read(writer_pid_path(&target, WRITER_LOCK_FILE)).unwrap(), record);
    }

    #[test]
    fn rit_a_successful_install_puts_the_stamped_copy_in_place_and_releases_the_target_lock() {
        let dir = temp_dir("install-success");
        let target = dir.join("target");
        let mut files = seed_files(&target);
        let nonce = install_seed(&mut files, None, &|| {}).unwrap();
        assert!(!writer_pid_path(&target, WRITER_LOCK_FILE).exists(), "the target's writer lock is released");
        assert!(!files.staged.exists(), "the staged name is gone: the database has one name");
        let installed = Store::open_reader(&files.db).unwrap();
        assert_eq!(installed.metadata(SEED_NONCE_KEY).unwrap().as_deref(), Some(nonce.as_str()));
    }

    #[test]
    fn rit_install_replaces_leftover_sidecar_files_with_the_staged_sidecar_before_the_database() {
        let stem = sidecar_stem();
        let leftovers =
            [format!("{stem}.db"), format!("{stem}-base-1.db"), format!("{stem}-base-1.db-wal"), format!("{stem}-delta.db-shm")];
        // (case, staged copies that exist, a staged copy that is missing, installs, sidecar files left in the target)
        let cases: [(&str, &[&str], Option<&str>, bool, Vec<String>); 3] = [
            ("whole sidecar", &["-base-5", ""], None, true, vec![format!("{stem}-base-5.db"), format!("{stem}.db")]),
            ("no sidecar", &[], None, true, vec![]),
            ("a copy fails", &["-base-5"], Some(""), false, vec![]),
        ];
        for (case, present, missing, installs, left) in cases {
            let dir = temp_dir(&format!("install-sidecar-{}", case.replace(' ', "-")));
            let target = dir.join("target");
            let mut files = seed_files(&target);
            for name in &leftovers {
                std::fs::write(files.dir.join(name), b"earlier index").unwrap();
            }
            let data = files.dir.clone();
            let staged = |rest: &str| {
                (data.join(format!("{DATABASE_FILENAME}.seed-1-00.tmp-search{rest}.db")), format!("{stem}{rest}.db"))
            };
            for rest in present {
                let (copy, name) = staged(rest);
                std::fs::write(&copy, name.as_bytes()).unwrap();
                files.staged_search.push((copy, name));
            }
            if let Some(rest) = missing {
                files.staged_search.push(staged(rest));
            }
            assert_eq!(install_seed(&mut files, None, &|| {}).is_ok(), installs, "{case}");
            assert_eq!(files.db.exists(), installs, "{case}: the database is linked only after the whole sidecar");
            let mut sidecar: Vec<_> = std::fs::read_dir(&files.dir).unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .filter(|name| name.contains("search")).collect();
            sidecar.sort();
            assert_eq!(sidecar, left, "{case}: leftovers and staged names are gone");
            for name in &left {
                assert_eq!(std::fs::read_to_string(files.dir.join(name)).unwrap(), *name, "{case}: {name} is the staged copy");
            }
        }
    }
}
