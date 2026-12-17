// codechi:test rit
//! Tests of `unpin_project`: real record files in a temp dir.

use super::root_string::root_string;
use super::write_hand_record::write_hand_record;
use super::{record_path, registry_dir, unpin_project};
use repo_state::git::temp_dir;
use std::fs;

mod integration {
    use super::*;

    #[test]
    fn zit_unpinning_unpinned_record_leaves_bytes_untouched() {
        let tree = temp_dir("registry-unpin-unchanged");
        let bytes = write_hand_record(&tree, &tree, 6);
        let rec = unpin_project(&tree, &tree).unwrap().unwrap();
        assert_eq!(rec.flags, 6);
        assert_eq!(rec.common_dir.as_deref(), Some("/repo.git"));
        assert_eq!(rec.seed_nonce.as_deref(), Some("seed-a"));
        assert_eq!(rec.registered_at, "2001-02-03T04:05:06Z");
        assert_eq!(fs::read(record_path(&tree, &root_string(&tree))).unwrap(), bytes);
    }

    #[test]
    fn zit_unpin_missing_or_invalid_record_returns_none() {
        let tree = temp_dir("registry-unpin-missing");
        assert_eq!(unpin_project(&tree, &tree).unwrap(), None);
        let path = record_path(&tree, &root_string(&tree));
        fs::create_dir_all(registry_dir(&tree)).unwrap();
        fs::write(&path, "not json").unwrap();
        assert_eq!(unpin_project(&tree, &tree).unwrap(), None);
        assert_eq!(fs::read_to_string(&path).unwrap(), "not json");
        fs::write(&path, r#"{"root":"/another-root","commonDir":null,"flags":1,"registeredAt":"x"}"#).unwrap();
        assert_eq!(unpin_project(&tree, &tree).unwrap(), None);
    }
}
