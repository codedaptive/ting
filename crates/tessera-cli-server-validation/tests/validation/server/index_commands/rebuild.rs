use super::*;

pub(super) fn validation_selected_target_rebuild_from_a_child_writes_the_custom_target() {
    let _slot = process_slot(false);
    // The custom folder is selected once for the nearest project root, and the rebuild scans that root's files,
    // not the child folder the command ran from.
    let p = Project::new(); p.source("alpha");
    let state = p.0.join("state");
    let custom = [("CCTING_DIR", ".custom")];
    let r = run_env(&p.0, &state, &custom, &["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    p.source("replacement");
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run_env(&child, &state, &custom, &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).exists());
    let names = names_at(&p.0.join(".custom").join(DATABASE_FILENAME));
    assert!(names.iter().any(|n| n == "replacement"), "{names:?}");
    assert!(!names.iter().any(|n| n == "alpha"), "{names:?}");
}

#[cfg(unix)]
pub(super) fn validation_selected_target_rebuild_then_sync_reuses_the_database_file() {
    let _slot = process_slot(false);
    use std::os::unix::fs::MetadataExt;
    let p = Project::new();
    let _server = ServerGuard::new(&p);
    let env = [("CCTING_NO_WATCH", "1")];
    let state = p.0.join("state");
    p.init_env(&env); p.source("replacement");
    let r = run_env(&p.0, &state, &env, &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    let rebuilt = std::fs::metadata(database_path(&p.0)).unwrap().ino();
    p.source("updated");
    let r = run_env(&p.0, &state, &env, &["sync"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert_eq!(std::fs::metadata(database_path(&p.0)).unwrap().ino(), rebuilt, "sync must reuse the file the rebuild wrote");
    assert!(p.names().iter().any(|n| n == "updated"));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).join("rebuild.pid").exists());
}
