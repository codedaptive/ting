// codechi:test zut
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use ::shared::{DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use super::layer_reader::LayerReader;
use super::layer_reader_tests::memory;
use super::{HeldVerdict, SparseNotRead};

pub(super) struct RecordingSource<'a> {
    pub inner: &'a dyn FileSource,
    pub calls: Mutex<Vec<(&'static str, PathBuf)>>,
    pub fail: Option<PathBuf>,
    pub fail_list: bool,
}

impl FileSource for RecordingSource<'_> {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        self.inner.read_files(requests, limit)
    }
    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.calls.lock().unwrap().push(("list", path.into()));
        if self.fail_list { return Err(FileSourceError::Io("list".into())); }
        self.inner.list_directory(path)
    }
    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.calls.lock().unwrap().push(("unnamed", path.into()));
        self.inner.unnamed_paths(path)
    }
    fn is_dir(&self, path: &Path) -> bool { self.inner.is_dir(path) }
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> { self.inner.canonicalize(path) }
    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.calls.lock().unwrap().push(("metadata", path.into()));
        if self.fail.as_deref() == Some(path) { return Err(FileSourceError::Io("probe".into())); }
        self.inner.metadata(path)
    }
    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> { self.inner.symlink_metadata(path) }
    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> { self.inner.read_link(path) }
}

#[test]
fn has_held_descendant_probes_only_supplied_prefixes() {
    let root = ::shared::git::canonical_path(Path::new("/descendant/top"));
    let inner = memory(&root, &[("top/out/present", "x")]);
    for (rel, prefixes, fail, expected, calls) in [
        ("out", None, false, false, vec![]),
        ("out", Some(vec!["out/present"]), false, true, vec!["out/present"]),
        ("out", Some(vec!["out/missing"]), false, false, vec!["out/missing"]),
        ("out", Some(vec!["out/present"]), true, false, vec!["out/present"]),
        ("out", Some(vec!["out/missing", "out/present"]), false, true, vec!["out/missing", "out/present"]),
        ("", Some(vec!["out/present"]), false, true, vec!["out/present"]),
    ] {
        let disk = RecordingSource { inner: &inner, calls: Mutex::new(vec![]), fail: fail.then(|| root.join("out/present")), fail_list: false };
        let held_prefixes = |_: &str| prefixes.as_ref().map(|v| v.iter().map(|s| (*s).to_owned()).collect());
        let reader = LayerReader { disk: &disk, commit: &inner, root: &root, held: &|_| HeldVerdict::NotHeld, held_prefixes: &held_prefixes };
        assert_eq!(reader.has_held_descendant(&root.join(rel), rel), Ok(expected), "{rel} {calls:?}");
        assert_eq!(*disk.calls.lock().unwrap(), calls.into_iter().map(|p| ("metadata", root.join(p))).collect::<Vec<_>>());
    }
}

#[test]
fn has_held_descendant_unknown_disk_never_probes_unknown_membership() {
    let root = ::shared::git::canonical_path(Path::new("/descendant-unknown/top"));
    let inner = memory(&root, &[("top/out/present", "x")]);
    for unknown in ["out/", "out/present"] {
        let disk = RecordingSource { inner: &inner, calls: Mutex::new(vec![]), fail: None, fail_list: false };
        let held = |path: &str| if path == unknown { HeldVerdict::Unknown } else { HeldVerdict::NotHeld };
        let reader = LayerReader { disk: &disk, commit: &inner, root: &root, held: &held,
            held_prefixes: &|_| Some(vec!["out/present".into()]) };
        let result = reader.has_held_descendant(&root.join("out"), "out");
        assert!(disk.calls.lock().unwrap().is_empty(), "{unknown}");
        assert_eq!(result, Err(SparseNotRead), "{unknown}");
    }
}
