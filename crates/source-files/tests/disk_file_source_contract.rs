// codechi:test zit
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::OpenOptionsExt;

use source_files::DiskFileSource;
use ::shared::{EntryKind, FileSource, FileSourceError};
use ::shared::test_support::{file_source_contract, make_fifo, ContractSubject, FileSourceFixture, TempDir};

#[test]
fn disk_matches_file_source_contract() {
    file_source_contract(|fixture| {
        let subject = build(fixture);
        for name in ["ten.txt", "big.txt", "dir/b.rs", "dir", "fifo"] {
            std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(subject.root.join(name)).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        }
        subject
    });
}

#[test]
fn metadata_reports_not_a_directory_for_child_of_file() {
    let tmp = TempDir::new("disk-source-not-a-directory");
    fs::write(tmp.join("file"), b"data").unwrap();
    assert_eq!(
        DiskFileSource.metadata(&tmp.join("file/child")),
        Err(FileSourceError::NotADirectory),
    );
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn disk_matches_file_source_unnamed_contract() {
    ::shared::test_support::file_source_unnamed_contract(build);
}

fn build(fixture: &FileSourceFixture) -> ContractSubject {
    let tmp = TempDir::new("disk-source");
    for dir in &fixture.dirs {
        fs::create_dir_all(tmp.join(dir)).unwrap();
    }
    for (name, bytes) in &fixture.files {
        let path = tmp.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    for (link, target) in &fixture.links {
        std::os::unix::fs::symlink(target, tmp.join(link)).unwrap();
    }
    for name in &fixture.others {
        make_fifo(&tmp.join(name));
    }
    for (name, kind) in &fixture.unnamed {
        let path = tmp.path.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        match kind {
            EntryKind::Directory => fs::create_dir(path).unwrap(),
            EntryKind::File => fs::write(path, []).unwrap(),
            EntryKind::Other => make_fifo(&path),
            EntryKind::Symlink => std::os::unix::fs::symlink(name, path).unwrap(),
        }
    }
    for (link, target) in &fixture.unnamed_links {
        std::os::unix::fs::symlink(target, tmp.path.join(link)).unwrap();
    }
    ContractSubject {
        source: Box::new(DiskFileSource),
        root: tmp.path.canonicalize().unwrap(),
        modified_at: Some(0),
        has_identity: true,
        keep: Box::new(tmp),
    }
}
