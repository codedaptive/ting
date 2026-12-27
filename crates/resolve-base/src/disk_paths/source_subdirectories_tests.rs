use super::source_subdirectories;
use ::shared::test_support::{
    file_source_contract, file_source_unnamed_contract, ContractSubject, FileSourceFixture,
    MemoryFileSource,
};
use ::shared::{
    DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
};
use std::path::{Path, PathBuf};

struct ReversedListing(MemoryFileSource);

impl FileSource for ReversedListing {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        self.0.read_files(requests, limit)
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        let mut listing = self.0.list_directory(path)?;
        listing.entries.reverse();
        Ok(listing)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.0.unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.0.is_dir(path)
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
}

#[test]
fn lists_only_directories_and_links_to_directories() {
    let root = Path::new("/p");
    let memory =
        |fixture: &FileSourceFixture| MemoryFileSource::from_fixture(root, fixture, None, false);
    let contract: &dyn FileSource = &memory(&FileSourceFixture::contract());
    let reversed: &dyn FileSource = &ReversedListing(memory(&FileSourceFixture::contract()));
    let unnamed: &dyn FileSource = &memory(&FileSourceFixture::unnamed_contract());
    for (label, source, path, expected) in [
        ("contract", contract, "", vec!["dir", "dirlink", "empty"]),
        ("contract", contract, "dir", vec!["sub"]),
        ("contract", contract, "missing", vec![]),
        ("reversed listing", reversed, "", vec!["dir", "dirlink", "empty"]),
        ("unnamed", unnamed, "", vec!["dir"]),
    ] {
        assert_eq!(
            source_subdirectories(source, &root.join(path)),
            expected,
            "{label}: {path}"
        );
    }
}

#[test]
fn reversed_listing_meets_the_file_source_contract() {
    let build = |fixture: &FileSourceFixture| {
        let root = PathBuf::from("/mem");
        ContractSubject {
            source: Box::new(ReversedListing(MemoryFileSource::from_fixture(
                &root, fixture, None, false,
            ))),
            root,
            modified_at: None,
            has_identity: false,
            keep: Box::new(()),
        }
    };
    file_source_contract(build);
    file_source_unnamed_contract(build);
}
