use crate::file_identity;
use crate::test_support::TempDir;

#[test]
fn only_regular_files_have_an_identity() {
    let dir = TempDir::new("identity");
    let file = dir.join("file");
    assert_eq!(file_identity(&file), None);
    assert_eq!(file_identity(&dir.join(".")), None);
    std::fs::write(&file, []).unwrap();
    assert!(file_identity(&file).is_some());
    #[cfg(not(unix))]
    assert_eq!(file_identity(&file), Some((0, 0)));
}

#[cfg(unix)]
#[test]
fn hard_links_share_identity_but_distinct_files_do_not() {
    let dir = TempDir::new("identity-links");
    let file = dir.join("file");
    let link = dir.join("link");
    let other = dir.join("other");
    std::fs::write(&file, []).unwrap();
    std::fs::hard_link(&file, &link).unwrap();
    std::fs::write(&other, []).unwrap();
    let identity = file_identity(&file).unwrap();
    assert_eq!(file_identity(&link).unwrap(), identity);
    assert_ne!(file_identity(&other).unwrap(), identity);
}
