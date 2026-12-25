// codechi:test zit
use super::{uninit_target_of, UninitTarget};
use ::shared::test_support::TempDir;
use ::store::location::{sidecar_path, StoreFileVerdict};

#[test]
fn zit_uninit_target_of_classifies_the_database() {
    let rows = [
        ("missing", UninitTarget::NotInitialized),
        ("empty", UninitTarget::NotInitialized),
        ("pending wal", UninitTarget::RemoveUnjudged),
        ("pending journal", UninitTarget::RemoveUnjudged),
        ("pending shm", UninitTarget::RemoveUnjudged),
        ("empty wal", UninitTarget::Kept(StoreFileVerdict::Foreign)),
        ("foreign", UninitTarget::Kept(StoreFileVerdict::Foreign)),
        ("ting", UninitTarget::Remove),
        #[cfg(unix)]
        ("symlink", UninitTarget::NotInitialized),
        #[cfg(unix)]
        ("directory", UninitTarget::Kept(StoreFileVerdict::Foreign)),
        #[cfg(unix)]
        ("unreadable", UninitTarget::Kept(StoreFileVerdict::Unknown)),
    ];
    for (case, expected) in rows {
        let tmp = TempDir::new("uninit-target-of");
        let db = tmp.join("ccting.db");
        match case {
            "missing" => {}
            "empty" => std::fs::write(&db, []).unwrap(),
            "pending wal" | "pending journal" | "pending shm" | "empty wal" | "foreign" | "unreadable" => {
                std::fs::write(&db, [b'x'; 512]).unwrap();
                match case {
                    "pending wal" => std::fs::write(sidecar_path(&db, "-wal"), [1]).unwrap(),
                    "pending journal" => std::fs::write(sidecar_path(&db, "-journal"), [1]).unwrap(),
                    "pending shm" => std::fs::write(sidecar_path(&db, "-shm"), [1]).unwrap(),
                    "empty wal" => std::fs::write(sidecar_path(&db, "-wal"), []).unwrap(),
                    _ => {}
                }
            }
            "ting" => {
                ::store::Store::open_writer(&db).unwrap().close().unwrap();
                for suffix in ["-wal", "-journal", "-shm"] {
                    let side = sidecar_path(&db, suffix);
                    if side.exists() {
                        assert_eq!(std::fs::metadata(&side).unwrap().len(), 0, "{case}: {suffix}");
                        std::fs::remove_file(side).unwrap();
                    }
                }
            }
            #[cfg(unix)]
            "symlink" => {
                let target = tmp.join("target.db");
                ::store::Store::open_writer(&target).unwrap().close().unwrap();
                std::os::unix::fs::symlink(target, &db).unwrap();
            }
            #[cfg(unix)]
            "directory" => std::fs::create_dir(&db).unwrap(),
            _ => unreachable!("{case}"),
        }
        #[cfg(unix)]
        if case == "unreadable" {
            use std::os::unix::fs::PermissionsExt;
            let original = std::fs::metadata(&db).unwrap().permissions();
            std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o000)).unwrap();
            if std::fs::File::open(&db).is_ok() {
                std::fs::set_permissions(&db, original).unwrap();
                panic!("{case}: the file stays readable at mode 000, so the row cannot prove Unknown");
            }
            let actual = uninit_target_of(&db);
            std::fs::set_permissions(&db, original).unwrap();
            assert_eq!(actual, expected, "{case}");
            continue;
        }
        assert_eq!(uninit_target_of(&db), expected, "{case}");
    }
}
