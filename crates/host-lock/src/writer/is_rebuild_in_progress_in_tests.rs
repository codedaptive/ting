// codechi:test zit
use super::is_rebuild_in_progress_in;
use ::store::location::DEFAULT_INDEX_DIR;
use super::test_lock_records::{put, record};
use super::test_project::project;

mod integration {
    use super::*;

    #[test]
    fn zit_only_another_live_holder_in_the_named_folder_is_a_rebuild() {
        // (case, folder the lock is in, holder pid, folder asked about, expected)
        let cases = [
            ("custom held, custom asked", Some(".custom"), 1, Some(".custom"), true),
            ("custom held, default asked", Some(".custom"), 1, None, false),
            ("default held, default asked", Some(DEFAULT_INDEX_DIR), 1, None, true),
            ("default held, custom asked", Some(DEFAULT_INDEX_DIR), 1, Some(".custom"), false),
            ("no lock, default asked", None, 1, None, false),
            ("no lock, custom asked", None, 1, Some(".custom"), false),
            ("own pid, custom asked", Some(".custom"), std::process::id(), Some(".custom"), false),
            ("own pid, default asked", Some(DEFAULT_INDEX_DIR), std::process::id(), None, false),
        ];
        for (case, held_in, pid, asked, expected) in cases {
            let (_tmp, root) = project("rebuild-in", "p");
            if let Some(dir) = held_in {
                put(&root.join(dir).join("rebuild.pid"), &record(pid));
            }
            assert_eq!(is_rebuild_in_progress_in(&root, asked), expected, "{case}");
        }
    }
}
