// codechi:test rit
use super::{install_changed_reason, InstallStamp};
use ::shared::test_repo::TempDir;
#[cfg(unix)]
use std::os::unix::fs::symlink;

#[test]
fn removed_file_is_reported_with_its_path() {
    let tmp = TempDir::new("install-removed");
    let exe = tmp.path.join("exe");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    std::fs::remove_file(&exe).unwrap();
    assert_eq!(install_changed_reason(&exe, &stamp, "1.2.3"), Some(format!("Install removed ({} is gone)", exe.display())));
}

#[test]
fn path_beneath_a_regular_file_is_removed() {
    let tmp = TempDir::new("install-notdir");
    let exe = tmp.path.join("exe");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    let invalid = exe.join("child");
    assert_eq!(install_changed_reason(&invalid, &stamp, "1.2.3"), Some(format!("Install removed ({} is gone)", invalid.display())));
}

#[test]
fn replacement_inode_is_reported() {
    let tmp = TempDir::new("install-replaced");
    let exe = tmp.path.join("exe");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    let replacement = tmp.path.join("replacement");
    std::fs::write(&replacement, b"new").unwrap();
    std::fs::rename(replacement, &exe).unwrap();
    assert_eq!(install_changed_reason(&exe, &stamp, "1.2.3").as_deref(), Some("Install replaced (this daemon is v1.2.3)"));
}

#[test]
fn rewrite_in_place_is_reported() {
    let tmp = TempDir::new("install-rewritten");
    let exe = tmp.path.join("exe");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    std::fs::write(&exe, b"longer contents").unwrap();
    assert_eq!(install_changed_reason(&exe, &stamp, "1.2.3").as_deref(), Some("Install replaced (this daemon is v1.2.3)"));
}

#[test]
fn unchanged_install_is_not_reported() {
    let tmp = TempDir::new("install-unchanged");
    let exe = tmp.path.join("exe");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    assert_eq!(install_changed_reason(&exe, &stamp, "1.2.3"), None);
}

#[cfg(unix)]
#[test]
fn symlink_loop_is_not_reported_as_removed() {
    let tmp = TempDir::new("install-loop");
    let exe = tmp.path.join("exe");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    std::fs::remove_file(&exe).unwrap();
    symlink(&exe, &exe).unwrap();
    assert_eq!(std::fs::metadata(&exe).unwrap_err().raw_os_error(), Some(libc::ELOOP));
    assert_eq!(install_changed_reason(&exe, &stamp, "1.2.3"), None);
}
