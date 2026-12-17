// codechi:test rit
use super::file_identity::file_identity;
use ::shared::test_repo::TempDir;

#[cfg(unix)]
#[test]
fn one_file_by_two_names_is_one_identity_and_another_file_is_not() {
    let tmp = TempDir::new("file-identity");
    std::fs::write(tmp.join("lock"), "1").unwrap();
    std::fs::hard_link(tmp.join("lock"), tmp.join("link")).unwrap();
    std::fs::write(tmp.join("other"), "1").unwrap();
    let identity = |name: &str| file_identity(&std::fs::metadata(tmp.join(name)).unwrap());
    assert_eq!(identity("link"), identity("lock"));
    assert_ne!(identity("other"), identity("lock"));
}

#[cfg(not(unix))]
#[test]
fn off_unix_every_file_is_zero_zero() {
    let tmp = TempDir::new("file-identity");
    for name in ["lock", "other"] {
        std::fs::write(tmp.join(name), name).unwrap();
        assert_eq!(file_identity(&std::fs::metadata(tmp.join(name)).unwrap()), (0, 0), "{name}");
    }
}
