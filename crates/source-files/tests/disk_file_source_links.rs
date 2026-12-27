// codechi:test zit
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use source_files::DiskFileSource;
use ::shared::test_support::TempDir;
use ::shared::{EntryKind, FileSource, FileSourceError};

#[test]
fn disk_file_source_link_reads() {
    let tmp = TempDir::new("disk-source-links");
    let root = tmp.path.canonicalize().unwrap();
    fs::write(root.join("ten.txt"), b"0123456789").unwrap();
    fs::create_dir(root.join("dir")).unwrap();
    create_link(Path::new("ten.txt"), &root.join("link.txt"), false);
    create_link(Path::new("dir"), &root.join("dirlink"), true);

    for (name, expected) in [
        ("ten.txt", Ok((EntryKind::File, Some(10)))),
        ("dir", Ok((EntryKind::Directory, None))),
        ("missing.txt", Err(FileSourceError::NotFound)),
        ("link.txt", Ok((EntryKind::Symlink, Some(7)))),
        ("dirlink", Ok((EntryKind::Symlink, Some(3)))),
    ] {
        let result = DiskFileSource.symlink_metadata(&root.join(name));
        match (result, expected) {
            (Ok(actual), Ok((kind, size))) => {
                assert_eq!(actual.kind, kind, "{name}");
                if let Some(size) = size {
                    assert_eq!(actual.size, size, "{name}");
                }
            }
            (Err(actual), Err(expected)) => assert_eq!(actual, expected, "{name}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
    }

    for (name, expected) in [
        ("link.txt", Ok(PathBuf::from("ten.txt"))),
        ("dirlink", Ok(PathBuf::from("dir"))),
        ("ten.txt", Err(FileSourceError::NotALink)),
        ("dir", Err(FileSourceError::NotALink)),
        ("missing.txt", Err(FileSourceError::NotFound)),
    ] {
        assert_eq!(DiskFileSource.read_link(&root.join(name)), expected, "{name}");
    }
}

#[cfg(unix)]
fn symlink(target: &Path, link: &Path, _: bool) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn symlink(target: &Path, link: &Path, directory: bool) -> std::io::Result<()> {
    if directory {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
}

fn create_link(target: &Path, link: &Path, directory: bool) {
    let result = symlink(target, link, directory);

    if let Err(error) = result {
        if error.kind() == ErrorKind::PermissionDenied || error.raw_os_error() == Some(1314) {
            panic!("cannot create a symbolic link here: Windows needs Developer Mode or the SeCreateSymbolicLinkPrivilege: {error}");
        }
        Err::<(), _>(error).unwrap();
    }
}
