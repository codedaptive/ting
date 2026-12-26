use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::shared::test_support::{
    file_source_contract, file_source_unnamed_contract, ContractSubject, FileSourceFixture,
    MemoryFileSource,
};
use ::shared::FileSource;

use super::recording_source::RecordingSource;

#[test]
fn zut_recording_source_records_files_read() {
    let memory = MemoryFileSource::from_fixture(
        Path::new("/p/root"),
        &FileSourceFixture::contract(),
        None,
        false,
    );
    for (root, path, bytes, recorded) in [
        (
            "/p/root",
            "/p/root/dir/b.rs",
            Some(&b"fn b() {}"[..]),
            vec!["dir/b.rs"],
        ),
        (
            "/p/root/dir",
            "/p/root/ten.txt",
            Some(&b"0123456789"[..]),
            vec!["/p/root/ten.txt"],
        ),
        ("/p/root", "/p/root/missing", None, vec![]),
    ] {
        let read = Arc::new(Mutex::new(BTreeSet::new()));
        let source = RecordingSource {
            inner: &memory,
            root: PathBuf::from(root),
            read: Arc::clone(&read),
        };
        let result = source
            .read_file(Path::new(path), 100)
            .ok()
            .and_then(|read| read.bytes);
        assert_eq!(result.as_deref(), bytes, "bytes {path}");
        let expected: BTreeSet<String> = recorded.into_iter().map(String::from).collect();
        assert_eq!(*read.lock().unwrap(), expected, "recorded {path}");
    }
    let read = Arc::new(Mutex::new(BTreeSet::new()));
    let source = RecordingSource {
        inner: &memory,
        root: PathBuf::from("/p/root"),
        read: Arc::clone(&read),
    };
    source
        .list_directory(Path::new("/p/root/dir"))
        .expect("dir lists");
    assert!(read.lock().unwrap().is_empty());
    let unnamed = MemoryFileSource::from_fixture(
        Path::new("/p"),
        &FileSourceFixture::unnamed_contract(),
        None,
        false,
    );
    let read = Arc::new(Mutex::new(BTreeSet::new()));
    let source = RecordingSource {
        inner: &unnamed,
        root: PathBuf::from("/p"),
        read: Arc::clone(&read),
    };
    let entries = source
        .unnamed_paths(Path::new("/p"))
        .expect("unnamed paths list");
    assert!(!entries.is_empty());
    assert!(read.lock().unwrap().is_empty());
}

#[test]
fn recording_source_meets_the_file_source_contract() {
    file_source_contract(recording);
}

#[test]
fn recording_source_meets_the_file_source_unnamed_contract() {
    file_source_unnamed_contract(recording);
}

fn recording(fixture: &FileSourceFixture) -> ContractSubject {
    let root = PathBuf::from("/mem");
    let inner: &'static MemoryFileSource = Box::leak(Box::new(MemoryFileSource::from_fixture(
        &root, fixture, None, false,
    )));
    ContractSubject {
        source: Box::new(RecordingSource {
            inner,
            root: root.clone(),
            read: Arc::new(Mutex::new(BTreeSet::new())),
        }),
        root,
        modified_at: None,
        has_identity: false,
        keep: Box::new(()),
    }
}
