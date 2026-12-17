//! Tests of `sibling_indexes`: unit cases.

use host_lock_index::writer_pid_path;
use host_lock_rebuild::REBUILD_LOCK_FILE;
use shared::test_support::TempDir;
use ccvcslib::SiblingWorkingCopy;
use repo_state_git::SiblingIndex;
use ::store_location::database_path;
use ::store_handle::Store;
use ::builder_seed::sibling_indexes;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_s124_siblings_carry_order_and_commits_and_only_complete_stores_are_indexed", move || {
        let root = TempDir::new("siblings");
        let indexed = root.join("indexed");
        let missing = root.join("missing");
        let foreign = root.join("foreign");
        let rebuilding = root.join("rebuilding");
        for path in [&indexed, &missing, &foreign, &rebuilding] {
            std::fs::create_dir(path).unwrap();
        }
        for path in [&indexed, &rebuilding] {
            let store = Store::open_writer(&database_path(path)).unwrap();
            store.set_metadata("fixture", "value", 1).unwrap();
        }
        let foreign_db = database_path(&foreign);
        std::fs::create_dir_all(foreign_db.parent().unwrap()).unwrap();
        std::fs::write(foreign_db, b"not a store").unwrap();
        std::fs::write(writer_pid_path(&rebuilding, REBUILD_LOCK_FILE), b"rebuilding").unwrap();
        let entries = vec![
            SiblingWorkingCopy { branch: None, root: indexed.clone(), revision: Some(ccvcslib::Revision("abc".into())) },
            SiblingWorkingCopy { branch: None, root: missing.clone(), revision: None },
            SiblingWorkingCopy { branch: None, root: foreign.clone(), revision: Some(ccvcslib::Revision("def".into())) },
            SiblingWorkingCopy { branch: None, root: rebuilding.clone(), revision: Some(ccvcslib::Revision("ghi".into())) },
        ];
        assert_eq!(sibling_indexes(&entries, &|_| false, None), vec![
            SiblingIndex { worktree: indexed, commit: Some(ccvcslib::Revision("abc".into())), indexed: true },
            SiblingIndex { worktree: missing, commit: None, indexed: false },
            SiblingIndex { worktree: foreign, commit: Some(ccvcslib::Revision("def".into())), indexed: false },
            SiblingIndex { worktree: rebuilding, commit: Some(ccvcslib::Revision("ghi".into())), indexed: false },
        ]);
    });

    cases.check("rit_s124_a_complete_store_the_rebuild_closure_holds_is_not_indexed", move || {
        let root = TempDir::new("siblings-held");
        let free = root.join("free");
        let held = root.join("held");
        for path in [&free, &held] {
            std::fs::create_dir(path).unwrap();
            let store = Store::open_writer(&database_path(path)).unwrap();
            store.set_metadata("fixture", "value", 1).unwrap();
        }
        let entries = vec![
            SiblingWorkingCopy { branch: None, root: free.clone(), revision: Some(ccvcslib::Revision("abc".into())) },
            SiblingWorkingCopy { branch: None, root: held.clone(), revision: Some(ccvcslib::Revision("def".into())) },
        ];
        let held_root = held.clone();
        assert_eq!(sibling_indexes(&entries, &|path| path == held_root.as_path(), None), vec![
            SiblingIndex { worktree: free, commit: Some(ccvcslib::Revision("abc".into())), indexed: true },
            SiblingIndex { worktree: held, commit: Some(ccvcslib::Revision("def".into())), indexed: false },
        ]);
    });
}
