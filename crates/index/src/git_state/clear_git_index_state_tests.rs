// codechi:test rit
use ::store::Store;

use super::git_state_test_support::store;
use super::{clear_git_index_state, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};

mod integration {
    use super::*;

    #[test]
    fn rit_clear_git_index_state() {
        // (case, stored commit, stored dirty set, through a reader, ok, commit after, dirty set after)
        #[rustfmt::skip]
        let rows: [(&str, Option<&str>, Option<&str>, bool, bool, Option<&str>, Option<&str>); 4] = [
            ("a recorded commit and set are emptied", Some("old"), Some(r#"{"commit":"old","paths":[]}"#), false, true, Some(""), Some("")),
            ("a commit with no set: both written empty", Some("old"), None, false, true, Some(""), Some("")),
            ("nothing stored: both written empty", None, None, false, true, Some(""), Some("")),
            ("a reader refuses: the keys stay", Some("old"), None, true, false, Some("old"), None),
        ];
        for (case, commit, held, reader, ok, commit_after, held_after) in rows {
            let (dir, writer) = store("clear-git-index-state");
            for (key, value) in [(INDEXED_AT_COMMIT_KEY, commit), (INDEXED_DIRTY_PATHS_KEY, held)] {
                if let Some(value) = value {
                    writer.set_metadata(key, value, 1).unwrap();
                }
            }
            let cleared = if reader {
                clear_git_index_state(&Store::open_reader(&dir.join("index.db")).unwrap(), 2)
            } else {
                clear_git_index_state(&writer, 2)
            };
            assert_eq!(cleared.is_ok(), ok, "{case}");
            assert_eq!(writer.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), commit_after, "{case}");
            assert_eq!(writer.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(), held_after, "{case}");
        }
    }
}
