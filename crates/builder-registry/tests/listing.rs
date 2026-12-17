use builder_registry::{list_registered_projects, registry_dir};
use shared::test_support::TempDir;
use std::fs;

#[test]
fn listing_accepts_absent_nonce_and_skips_invalid_records() {
    let tree = TempDir::new("registry-list-invalid");
    let state = &tree;
    let dir = registry_dir(state);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("valid.json"),
        r#"{"root":"/valid","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z"}"#,
    )
    .unwrap();
    fs::write(
        dir.join("bad-nonce.json"),
        r#"{"root":"/bad-nonce","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z","seedNonce":42}"#,
    )
    .unwrap();
    fs::write(
        dir.join("null-nonce.json"),
        r#"{"root":"/null-nonce","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z","seedNonce":null}"#,
    )
    .unwrap();
    fs::write(
        dir.join("missing-common.json"),
        r#"{"root":"/missing-common","flags":2,"registeredAt":"2001-02-03T04:05:06Z"}"#,
    )
    .unwrap();
    fs::write(dir.join("bad-json.json"), "{").unwrap();
    let records = list_registered_projects(state);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].root, "/valid");
    assert_eq!(records[0].flags, 2);
    assert_eq!(records[0].seed_nonce, None);
    assert_eq!(records[0].common_dir, None);
}

#[test]
fn listing_missing_or_unreadable_directory_is_empty() {
    let tree = TempDir::new("registry-list-missing");
    assert!(list_registered_projects(&tree).is_empty());
    fs::write(registry_dir(&tree), "not a directory").unwrap();
    assert!(list_registered_projects(&tree).is_empty());
}

#[test]
fn listing_ignores_non_json_and_sorts_by_root() {
    let tree = TempDir::new("registry-list-order");
    let dir = registry_dir(&tree);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.json"), r#"{"root":"/zeta","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
    fs::write(dir.join("z.json"), r#"{"root":"/alpha","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
    fs::write(dir.join("ignored.lock"), r#"{"root":"/aardvark","commonDir":null,"flags":0,"registeredAt":"x"}"#)
        .unwrap();
    assert_eq!(
        list_registered_projects(&tree).iter().map(|p| p.root.as_str()).collect::<Vec<_>>(),
        ["/alpha", "/zeta"]
    );
}
