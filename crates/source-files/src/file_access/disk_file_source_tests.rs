// codechi:test zit
#![cfg(unix)]

use std::fs;

use super::DiskFileSource;
use crate::test_support::make_fifo;
use ::shared::EntryKind;
use ::shared::test_support::{file_source_contract, ContractSubject, FileSourceFixture, TempDir};

#[test]
#[ignore = "real temp dir"]
fn disk_matches_file_source_contract() {
    file_source_contract(|fixture| {
        let subject = build(fixture);
        for name in ["ten.txt", "big.txt", "dir/b.rs", "dir", "fifo"] {
            crate::limits::open_source(&subject.root.join(name)).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        }
        subject
    });
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
#[ignore = "real temp dir"]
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
