// codechi:test rit
//! Tests of `list_registered_projects`: real record files in a temp dir.

use super::{list_registered_projects, registry_dir};
use repo_state::git::temp_dir;
use std::fs;

mod integration {
    use super::*;

    #[test]
    fn zit_listing_accepts_absent_nonce_and_skips_invalid_records() {
        let tree = temp_dir("registry-list-invalid");
        let state = &tree;
        let dir = registry_dir(state);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("valid.json"), r#"{"root":"/valid","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z"}"#).unwrap();
        fs::write(dir.join("bad-nonce.json"), r#"{"root":"/bad-nonce","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z","seedNonce":42}"#).unwrap();
        fs::write(dir.join("null-nonce.json"), r#"{"root":"/null-nonce","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z","seedNonce":null}"#).unwrap();
        fs::write(dir.join("missing-common.json"), r#"{"root":"/missing-common","flags":2,"registeredAt":"2001-02-03T04:05:06Z"}"#).unwrap();
        fs::write(dir.join("bad-json.json"), "{").unwrap();
        let records = list_registered_projects(state);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].root, "/valid");
        assert_eq!(records[0].flags, 2);
        assert_eq!(records[0].seed_nonce, None);
        assert_eq!(records[0].common_dir, None);
    }

    #[test]
    fn zit_listing_missing_or_unreadable_directory_is_empty() {
        let tree = temp_dir("registry-list-missing");
        assert!(list_registered_projects(&tree).is_empty());
        fs::write(registry_dir(&tree), "not a directory").unwrap();
        assert!(list_registered_projects(&tree).is_empty());
    }

    #[test]
    fn zit_listing_ignores_non_json_and_sorts_by_root() {
        let tree = temp_dir("registry-list-order");
        let dir = registry_dir(&tree);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.json"), r#"{"root":"/zeta","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
        fs::write(dir.join("z.json"), r#"{"root":"/alpha","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
        fs::write(dir.join("ignored.lock"), r#"{"root":"/aardvark","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
        assert_eq!(list_registered_projects(&tree).iter().map(|p| p.root.as_str()).collect::<Vec<_>>(), ["/alpha", "/zeta"]);
    }
}
