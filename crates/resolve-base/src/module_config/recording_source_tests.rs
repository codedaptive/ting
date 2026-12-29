use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::shared::test_support::{
    file_source_contract, file_source_unnamed_contract, ContractSubject, FileSourceFixture,
    MemoryFileSource,
};
use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
};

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
}

#[test]
fn zut_recording_source_lists_without_reading() {
    for (root, fixture, unnamed, link) in [
        ("/p/root", FileSourceFixture::contract(), false, Some("c.rs")),
        ("/p", FileSourceFixture::unnamed_contract(), true, None),
    ] {
        let inner = NoReads(MemoryFileSource::from_fixture(
            Path::new(root),
            &fixture,
            None,
            false,
        ));
        let read = Arc::new(Mutex::new(BTreeSet::new()));
        let source = RecordingSource {
            inner: &inner,
            root: PathBuf::from(root),
            read: Arc::clone(&read),
        };
        let entries = source
            .unnamed_paths(Path::new(root))
            .expect("unnamed paths list");
        assert_eq!(!entries.is_empty(), unnamed, "unnamed entries under {root}");
        source.list_directory(Path::new(root)).expect("root lists");
        let clink = Path::new(root).join("dir/sub/clink");
        let _ = source.symlink_metadata(&clink);
        assert_eq!(
            source.read_link(&clink).ok(),
            link.map(PathBuf::from),
            "read_link under {root}"
        );
        assert!(
            read.lock().unwrap().is_empty(),
            "link reads and listing record nothing under {root}"
        );
    }
}

pub(super) struct NoReads(pub(super) MemoryFileSource);

impl FileSource for NoReads {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> {
        panic!("read_files called while listing")
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.0.list_directory(path)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.0.unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.0.is_dir(path)
    }

    fn dir_state(&self, path: &Path) -> DirState {
        if path.ends_with("unread") { DirState::NotRead } else { self.0.dir_state(path) }
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.0.canonicalize(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.0.metadata(path)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.0.symlink_metadata(path)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.0.read_link(path)
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.exists(path)
    }
}

#[test]
fn zut_recording_source_preserves_directory_states_without_recording_reads() {
    let root = Path::new("/p/root");
    let inner = NoReads(MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false));
    let read = Arc::new(Mutex::new(BTreeSet::new()));
    let source = RecordingSource { inner: &inner, root: root.to_path_buf(), read: Arc::clone(&read) };
    for (path, state) in [("dir", DirState::Dir), ("missing", DirState::NotDir), ("unread", DirState::NotRead)] {
        assert_eq!(source.dir_state(&root.join(path)), state, "{path}");
        assert!(read.lock().unwrap().is_empty(), "{path}");
    }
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
