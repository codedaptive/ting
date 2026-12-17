// codechi:test rit
use super::state_dir_identity;
use ::shared::test_repo::TempDir;

#[test]
fn one_directory_has_one_identity_by_any_spelling_and_a_missing_one_has_none() {
    let tmp = TempDir::new("state-id");
    let id = state_dir_identity(&tmp.path).unwrap();
    std::fs::create_dir(tmp.join("x")).unwrap();
    assert_eq!(state_dir_identity(&tmp.join("x/..")), Some(id.clone()));
    let (dev, ino) = id.split_once(':').unwrap();
    assert!(
        dev.parse::<u64>().is_ok() && ino.parse::<u64>().is_ok(),
        "{id}"
    );
    std::fs::create_dir(tmp.join("copy")).unwrap();
    assert_ne!(state_dir_identity(&tmp.join("copy")), Some(id));
    assert_eq!(state_dir_identity(&tmp.join("missing")), None);
}
