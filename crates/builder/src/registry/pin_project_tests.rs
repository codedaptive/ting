// codechi:test rit
//! Tests of `pin_project`: real record files in a temp dir.

use super::root_string::root_string;
use super::write_hand_record::write_hand_record;
use super::{pin_project, record_path, registered_project_of, unpin_project};
use repo_state::git::temp_dir;
use std::fs;

mod integration {
    use super::*;

    #[test]
    fn zit_pinning_already_pinned_record_leaves_bytes_untouched() {
        let tree = temp_dir("registry-pin-unchanged");
        let bytes = write_hand_record(&tree, &tree, 7);
        let rec = pin_project(&tree, &tree).unwrap();
        assert_eq!(rec.flags, 7);
        assert_eq!(rec.common_dir.as_deref(), Some("/repo.git"));
        assert_eq!(rec.seed_nonce.as_deref(), Some("seed-a"));
        assert_eq!(rec.registered_at, "2001-02-03T04:05:06Z");
        assert_eq!(fs::read(record_path(&tree, &root_string(&tree))).unwrap(), bytes);
    }

    #[test]
    fn zit_pin_and_unpin_preserve_other_bits_and_fields() {
        let tree = temp_dir("registry-preserve-fields");
        write_hand_record(&tree, &tree, 6);
        let pinned = pin_project(&tree, &tree).unwrap();
        assert_eq!(pinned.flags, 7);
        assert_eq!(pinned.common_dir.as_deref(), Some("/repo.git"));
        assert_eq!(pinned.seed_nonce.as_deref(), Some("seed-a"));
        assert_eq!(pinned.registered_at, "2001-02-03T04:05:06Z");
        let unpinned = unpin_project(&tree, &tree).unwrap().unwrap();
        assert_eq!(unpinned.flags, 6);
        assert_eq!(unpinned.common_dir.as_deref(), Some("/repo.git"));
        assert_eq!(unpinned.seed_nonce.as_deref(), Some("seed-a"));
        assert_eq!(unpinned.registered_at, "2001-02-03T04:05:06Z");
        assert_eq!(registered_project_of(&tree, &tree), Some(unpinned));
    }
}
