// codechi:test zit
use std::fs;
use std::path::Path;

use store::location::{remove_empty_index_dir_in, DiskEntryRemoval};

use crate::temp_dir::TempDir;

#[test]
fn remove_empty_index_dir_in_cases() {
    for label in ["empty", "nonempty", "missing", "file"] {
        let dir = TempDir::new(label);
        let root = dir.join("project");
        let index = root.join("idx");
        fs::create_dir_all(&root).unwrap();
        match label {
            "empty" => fs::create_dir(&index).unwrap(),
            "nonempty" => {
                fs::create_dir(&index).unwrap();
                fs::write(index.join("notes.txt"), b"keep").unwrap();
            }
            "file" => fs::write(&index, b"file").unwrap(),
            _ => {}
        }
        let result = remove_empty_index_dir_in(&DiskEntryRemoval, &root, Some("idx"));
        match label {
            "empty" => {
                assert!(result.unwrap(), "{label}");
                assert!(fs::symlink_metadata(&index).is_err(), "{label}");
            }
            "nonempty" => {
                assert_eq!(result.unwrap_err().path, index, "{label}");
                assert!(index.is_dir());
                assert_eq!(fs::read(index.join("notes.txt")).unwrap(), b"keep");
            }
            "missing" => {
                assert!(!result.unwrap(), "{label}");
                assert!(fs::symlink_metadata(&index).is_err(), "{label}");
            }
            "file" => {
                assert!(!result.unwrap(), "{label}");
                assert_eq!(fs::read(&index).unwrap(), b"file");
            }
            _ => unreachable!(),
        }
    }
}

fn link_case(link: fn(&Path, &Path)) {
    let dir = TempDir::new("empty-index-link");
    let root = dir.join("project");
    let index = root.join("idx");
    let target = dir.join("target");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir(&target).unwrap();
    link(&target, &index);
    fs::write(target.join("keep"), b"outside").unwrap();
    assert!(remove_empty_index_dir_in(&DiskEntryRemoval, &root, Some("idx")).unwrap());
    assert!(fs::symlink_metadata(&index).is_err());
    assert_eq!(fs::read(target.join("keep")).unwrap(), b"outside");
}

#[cfg(unix)]
#[test]
fn remove_empty_index_dir_in_link() {
    fn link(target: &Path, path: &Path) { std::os::unix::fs::symlink(target, path).unwrap(); }
    link_case(link);
}

#[cfg(windows)]
#[test]
fn remove_empty_index_dir_in_link() {
    fn link(target: &Path, path: &Path) { std::os::windows::fs::symlink_dir(target, path).unwrap(); }
    link_case(link);
}
