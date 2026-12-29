use super::{rank_paths, search_files_with, CappedHits, GrepOptions};
use crate::folder::{sparse_head_test_support::SparseHead, sparse_top_of};
use ::ccvcslib::VcsError;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{
    DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct CountingSource<'a> {
    inner: &'a MemoryFileSource,
    asked: Mutex<Vec<PathBuf>>,
}

impl CountingSource<'_> {
    fn ask(&self, path: &Path) -> &MemoryFileSource {
        self.asked.lock().unwrap().push(path.to_path_buf());
        self.inner
    }
}

impl FileSource for CountingSource<'_> {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        self.asked
            .lock()
            .unwrap()
            .extend(requests.iter().map(|request| request.path.clone()));
        self.inner.read_files(requests, limit)
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.ask(path).list_directory(path)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.ask(path).unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.ask(path).is_dir(path)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.ask(path).canonicalize(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.ask(path).metadata(path)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.ask(path).symlink_metadata(path)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.ask(path).read_link(path)
    }
}

#[test]
fn zut_search_files_with_sparse_membership() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("grep-sparse");
    let mut fixture = FileSourceFixture::contract();
    for path in ["faulty/a.rs", "held/a.rs", "left/a.rs"] {
        fixture.files.push((path.into(), b"fn a() {}".to_vec()));
    }
    let memory = MemoryFileSource::from_fixture(&root, &fixture, None, false);
    for (name, error, paths, expected, asks_disk) in [
        (
            "unknown top leaves every file unread without disk access",
            Some(VcsError::Unavailable),
            ["held/a.rs", "missing.rs", "dir/b.rs"],
            (3, 0),
            false,
        ),
        (
            "unknown first path does not block a later held file",
            None,
            ["faulty/a.rs", "missing.rs", "dir/b.rs"],
            (2, 1),
            true,
        ),
        (
            "unknown later path is skipped before any disk access to it",
            None,
            ["missing.rs", "faulty/a.rs", "dir/b.rs"],
            (2, 1),
            true,
        ),
        (
            "held files are searched after a missing file",
            None,
            ["missing.rs", "held/a.rs", "dir/b.rs"],
            (1, 2),
            true,
        ),
        (
            "plain folder searches both present files without sparse restrictions",
            Some(VcsError::NotAWorkingCopy),
            ["missing.rs", "faulty/a.rs", "dir/b.rs"],
            (1, 2),
            true,
        ),
    ] {
        let vcs = SparseHead {
            root: root.clone(),
            error,
            ..Default::default()
        };
        let source = CountingSource {
            inner: &memory,
            asked: Mutex::default(),
        };
        let paths = paths.map(String::from);
        let mut hits = CappedHits::new(rank_paths(&paths), 2);
        let unread = search_files_with(
            &vcs,
            &source,
            &root,
            false,
            &sparse_top_of(&vcs, &root),
            &paths,
            "fn",
            &GrepOptions::default(),
            &mut hits,
        )
        .unwrap();
        assert_eq!((unread, hits.total), expected, "{name}");
        let asked = source.asked.into_inner().unwrap();
        assert_eq!(!asked.is_empty(), asks_disk, "{name}: {asked:?}");
        if vcs.error.is_none() {
            assert!(
                !asked.iter().any(|path| path.ends_with("faulty/a.rs")),
                "{name}: {asked:?}"
            );
            assert!(
                hits.kept().iter().any(|hit| hit.path == "dir/b.rs"),
                "{name}"
            );
        }
    }
    for (name, layered, error, revision_error, paths, blob_path, expected_unread, expected_hits) in [
        ("layered view hit", true, None, false, vec!["faulty/a.rs"], "faulty/a.rs", 0, 1),
        ("layered view failure", true, None, true, vec!["faulty/a.rs"], "faulty/a.rs", 1, 0),
        ("flat unknown", false, None, false, vec!["faulty/a.rs"], "faulty/a.rs", 1, 0),
        ("flat left-out path", false, None, false, vec!["left/a.rs"], "left/a.rs", 1, 0),
        ("layered unknown top", true, Some(VcsError::Unavailable), false, vec!["faulty/a.rs", "held/a.rs", "missing.rs"], "faulty/a.rs", 3, 0),
        ("layered left-out view hit", true, None, false, vec!["left/a.rs"], "left/a.rs", 0, 1),
        ("layered left-out view failure", true, None, true, vec!["left/a.rs"], "left/a.rs", 1, 0),
    ] {
        let vcs = SparseHead {
            root: root.clone(),
            error,
            revision_error,
            blob: Some((blob_path, b"fn view_only() {}")),
            ..Default::default()
        };
        let source = CountingSource { inner: &memory, asked: Mutex::default() };
        let paths: Vec<String> = paths.into_iter().map(String::from).collect();
        let mut hits = CappedHits::new(rank_paths(&paths), 2);
        let unread = search_files_with(
            &vcs,
            &source,
            &root,
            layered,
            &sparse_top_of(&vcs, &root),
            &paths,
            "view_only",
            &GrepOptions::default(),
            &mut hits,
        )
        .unwrap();
        assert_eq!((unread, hits.total), (expected_unread, expected_hits), "{name}");
        assert!(source.asked.into_inner().unwrap().is_empty(), "{name}");
        if expected_hits == 1 {
            assert_eq!(hits.kept()[0].text, "fn view_only() {}", "{name}");
        }
    }
}
