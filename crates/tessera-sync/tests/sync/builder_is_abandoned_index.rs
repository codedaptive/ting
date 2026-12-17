//! `builder_seed::is_abandoned_index` over real lock files and a real store: when a killed build's index is abandoned.

use std::path::Path;

use ::builder_seed::is_abandoned_index;
use ::host_lock_index::writer_pid_path;
use ::host_lock_rebuild::REBUILD_LOCK_FILE;
use ::host_lock_writer::WRITER_LOCK_FILE;
use ::index_status::INDEX_STATE_KEY;
use shared::test_support::TempDir;
use ::shared::test_pids::dead_pid;
use ::store_location::database_path;
use ::store_handle::Store;

/// Writes the index of `root`, with `state` as its `index_state`, or with no state row.
fn index_with_state(root: &Path, state: Option<&str>) {
    let store = Store::open_writer(&database_path(root)).unwrap();
    if let Some(state) = state {
        store.set_metadata(INDEX_STATE_KEY, state, 1).unwrap();
    }
    store.close().unwrap();
}

/// Writes a record naming `pid` to `lock_file` of `root`.
fn put_lock(root: &Path, lock_file: &str, pid: u32) {
    let record = format!("{{\"pid\":{pid},\"mode\":\"rebuild\",\"startedAt\":1}}\n");
    std::fs::write(writer_pid_path(root, lock_file), record).unwrap();
}

/// Makes a checkout whose build was killed before its store schema was written.
fn killed_build(root: &Path) {
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let db = database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, []).unwrap();
    put_lock(root, REBUILD_LOCK_FILE, dead_pid());
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_is_abandoned_index_judges_a_killed_build", move || {
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut rows: Vec<(&str, fn(&Path), bool, bool)> = vec![
            ("killed build", |_| {}, false, true),
            ("dead writer.pid holder", |root| put_lock(root, WRITER_LOCK_FILE, dead_pid()), false, true),
            ("no rebuild.pid", |root| std::fs::remove_file(writer_pid_path(root, REBUILD_LOCK_FILE)).unwrap(), false, false),
            ("no .git", |root| std::fs::remove_dir(root.join(".git")).unwrap(), false, false),
            ("rebuild held", |_| {}, true, false),
            ("rebuild.pid is this process's", |root| put_lock(root, REBUILD_LOCK_FILE, std::process::id()), false, false),
            ("schema with indexing state", |root| index_with_state(root, Some("indexing")), false, false),
            ("schema with complete state", |root| index_with_state(root, Some("complete")), false, false),
            ("live writer.pid holder", |root| put_lock(root, WRITER_LOCK_FILE, std::process::id()), false, false),
        ];
        #[cfg(unix)]
        rows.push(("dangling .git link", |root| {
            std::fs::remove_dir(root.join(".git")).unwrap();
            std::os::unix::fs::symlink(root.join("missing"), root.join(".git")).unwrap();
        }, false, false));
        let mut failed = Vec::new();
        for (row, (name, tweak, held, expected)) in rows.into_iter().enumerate() {
            let root = TempDir::new(&format!("abandoned-index-{row}"));
            killed_build(&root);
            tweak(&root);
            let got = is_abandoned_index(&root, &|_| held, None);
            if got != expected {
                failed.push(format!("{name}: expected {expected}, got {got}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    });
}
