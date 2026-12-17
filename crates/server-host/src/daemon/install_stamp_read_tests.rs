// codechi:test rit
use super::InstallStamp;
use ::shared::test_repo::TempDir;

#[test]
fn reading_the_same_file_twice_yields_equal_stamps() {
    let tmp = TempDir::new("stamp-same");
    let path = tmp.path.join("exe");
    std::fs::write(&path, b"contents").unwrap();
    assert_eq!(InstallStamp::read(&path).unwrap(), InstallStamp::read(&path).unwrap());
}

#[test]
fn missing_file_preserves_enoent() {
    let tmp = TempDir::new("stamp-missing");
    #[cfg(unix)]
    assert_eq!(InstallStamp::read(&tmp.path.join("missing")).unwrap_err().raw_os_error(), Some(libc::ENOENT));
    #[cfg(not(unix))]
    assert_eq!(InstallStamp::read(&tmp.path.join("missing")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
}
