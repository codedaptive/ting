// codechi:test zit
use super::check_index_currency;
use ::server_core::projects::ProjectHandle;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::queries_shared::{ChangeStatus, ChangedFile};
use ::shared::{DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use ::tool_support::folder::{sparse_top_of, SparseTop};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use vcs::Vcs;

struct ObservedDisk {
    path: PathBuf,
    accesses: Mutex<Vec<PathBuf>>,
}

impl ObservedDisk {
    fn record(&self, path: &Path) {
        if path == self.path {
            self.accesses.lock().unwrap().push(path.to_path_buf());
        }
    }
}

impl FileSource for ObservedDisk {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        for request in requests { self.record(&request.path); }
        ::source_files::DiskFileSource.read_files(requests, limit)
    }
    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.record(path);
        ::source_files::DiskFileSource.list_directory(path)
    }
    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.record(path);
        ::source_files::DiskFileSource.unnamed_paths(path)
    }
    fn is_dir(&self, path: &Path) -> bool {
        self.record(path);
        ::source_files::DiskFileSource.is_dir(path)
    }
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.record(path);
        ::source_files::DiskFileSource.canonicalize(path)
    }
    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.record(path);
        ::source_files::DiskFileSource.metadata(path)
    }
    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.record(path);
        ::source_files::DiskFileSource.symlink_metadata(path)
    }
    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.record(path);
        ::source_files::DiskFileSource.read_link(path)
    }
}


#[test]
fn check_index_currency_uses_memory_file_bytes() {
    for (stored, expected) in [
        ("different", vec!["a.rs".to_owned()]),
        ("509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd", vec![]),
    ] {
        let record = ::shared::FileRecord { content_hash: stored.into(), ..file_record("a.rs", Language::Rust, 0) };
        let fixture_project = TestProject::with_rows("currency-memory", &[], &[], &[record], false);
        let mut fixture = FileSourceFixture::contract();
        fixture.files = vec![("a.rs".into(), b"fn a() {}\n".to_vec())];
        let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
        let project = fixture_project.open();
        let changed = ChangedFile { path: "a.rs".into(), status: ChangeStatus::Modified, old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false };
        assert_eq!(check_index_currency(project.graph().store(), &files, project.root(), &[changed], &::shared::git::default_vcs(), &::tool_support::folder::SparseTop::Held).unwrap(), (expected, Vec::<String>::new()), "{stored}");
    }
}

#[test]
fn check_index_currency_sparse_membership() {
    let path = "outside/b.rs";
    let record = ::shared::FileRecord { content_hash: "different".into(), ..file_record(path, Language::Rust, 0) };
    let fixture = TestProject::with_rows("currency-sparse", &[], &[], &[record], false);
    fixture.sparse_checkout(&[("inside/a.rs", "fn a() {}\n"), (path, "fn b() {}\n")], "inside");
    let disk_path = fixture.root().join(path);
    std::fs::create_dir_all(disk_path.parent().unwrap()).unwrap();
    std::fs::write(&disk_path, b"fn changed() {}\n").unwrap();
    let vcs = ::shared::git::default_vcs();
    let top = sparse_top_of(&vcs, fixture.root());
    assert!(matches!(&top, SparseTop::Under { .. }));
    assert_eq!(vcs.sparse_leaves_out(fixture.root(), path).unwrap(), true);
    let project = fixture.open();
    let changed = ChangedFile { path: path.into(), status: ChangeStatus::Modified, old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false };
    for (name, sparse, expected_unsynced, expected_unread, accesses_disk) in [
        ("left out", &top, vec![], vec![], false),
        ("unknown", &SparseTop::Unknown, vec![], vec![path.to_string()], false),
        ("held", &SparseTop::Held, vec![path.to_string()], vec![], true),
    ] {
        let files = ObservedDisk { path: disk_path.clone(), accesses: Mutex::new(vec![]) };
        let result = check_index_currency(project.graph().store(), &files, project.root(), &[changed.clone()], &vcs, sparse).unwrap();
        assert_eq!(result, (expected_unsynced, expected_unread), "{name}");
        assert_eq!(!files.accesses.lock().unwrap().is_empty(), accesses_disk, "{name}");
    }
}
