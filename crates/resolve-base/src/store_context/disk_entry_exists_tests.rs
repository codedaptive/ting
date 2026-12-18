// codechi:test rit
use super::disk_entry_exists::disk_entry_exists;
use ::shared::test_support::TempDir;

#[test]
#[ignore = "wider than a unit test: writes real files on disk"]
fn zut_disk_entry_exists_directory() {
    let temp = TempDir::new("disk-entry-directory");
    std::fs::create_dir(temp.join("src")).unwrap();
    assert!(disk_entry_exists(&temp.path, "src"));
}

#[test]
#[ignore = "wider than a unit test: writes real files on disk"]
fn zut_disk_entry_exists_file() {
    let temp = TempDir::new("disk-entry-file");
    std::fs::write(temp.join("a.ts"), "a").unwrap();
    assert!(disk_entry_exists(&temp.path, "a.ts"));
}

#[test]
#[ignore = "wider than a unit test: writes real files on disk"]
fn zut_disk_entry_exists_missing() {
    let temp = TempDir::new("disk-entry-missing");
    assert!(!disk_entry_exists(&temp.path, "missing"));
}

#[test]
#[ignore = "wider than a unit test: writes real files on disk"]
fn zut_disk_entry_exists_rejects_outside_directory() {
    let temp = TempDir::new("disk-entry-outside");
    std::fs::create_dir(temp.join("root")).unwrap();
    std::fs::create_dir(temp.join("outside")).unwrap();
    assert!(!disk_entry_exists(&temp.join("root"), "../outside"));
}

#[cfg(unix)]
#[test]
#[ignore = "wider than a unit test: writes real files on disk"]
fn zut_disk_entry_exists_follows_symlink_to_outside_directory() {
    let temp = TempDir::new("disk-entry-symlink");
    std::fs::create_dir(temp.join("root")).unwrap();
    std::fs::create_dir(temp.join("outside")).unwrap();
    std::os::unix::fs::symlink(temp.join("outside"), temp.join("root/link")).unwrap();
    assert!(disk_entry_exists(&temp.join("root"), "link"));
}
