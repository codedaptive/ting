// codechi:test zut
use super::layer_path_after::layer_path_after;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::{temp_dir, Revision, SparseNotRead, VcsError};
use ::shared::{DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use std::path::{Path, PathBuf};

struct Source(Result<Vec<u8>, FileSourceError>);

impl FileSource for Source {
    fn read_files(&self, requests: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> {
        requests.iter().map(|request| self.0.clone().map(|bytes| FileRead {
            path: request.path.clone(),
            size: bytes.len().try_into().unwrap(),
            modified_at: None,
            bytes: Some(bytes),
        })).collect()
    }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { unreachable!() }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { unreachable!() }
    fn is_dir(&self, _: &Path) -> bool { unreachable!() }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unreachable!() }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unreachable!() }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unreachable!() }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unreachable!() }
}

#[test]
fn held_paths_use_the_supplied_source_and_keep_unread_distinct_from_absent() {
    let folder = Path::new("/virtual-source");
    let vcs = FakeVcs::default();
    for (name, source, expected) in [
        ("source bytes", Ok(b"source".to_vec()), Ok(Some("source"))),
        ("absent", Err(FileSourceError::NotFound), Ok(None)),
        ("unreadable", Err(FileSourceError::Io("denied".into())), Err(SparseNotRead)),
        ("invalid utf8", Ok(vec![0xff]), Err(SparseNotRead)),
    ] {
        let result = layer_path_after(&vcs, &folder, &Revision("h2".into()), "held.rs", Some(true), &Source(source));
        assert_eq!(result, expected.map(|value| value.map(String::from)), "{name}");
    }
}

#[test]
fn only_left_out_paths_are_read_from_head() {
    let folder = temp_dir("layer-path-after");
    std::fs::write(folder.join("held.rs"), "disk").unwrap();
    for (path, holds, top_fails, revision_fails, expected, calls) in [
        ("held.rs", Some(true), false, false, Ok(Some("disk")), 0),
        ("sparse.rs", Some(false), false, false, Ok(Some("head")), 1),
        ("gone.rs", Some(false), false, false, Ok(None), 1),
        ("sparse.rs", Some(false), true, false, Err(SparseNotRead), 0),
        ("held.rs", None, false, false, Err(SparseNotRead), 0),
        ("sparse.rs", Some(false), false, true, Err(SparseNotRead), 1),
    ] {
        let top = folder.to_path_buf();
        let vcs = FakeVcs {
            working_copy_root: Box::new(move |_| {
                if top_fails { Err(VcsError::Failed("denied".into())) } else { Ok(top.clone()) }
            }),
            file_at_revision: Box::new(move |_, revision, requested| {
                assert_eq!(revision.0, "h2");
                assert_eq!(requested, path);
                if revision_fails {
                    Err(VcsError::Failed("revision read failed".into()))
                } else {
                    Ok((requested == "sparse.rs").then(|| "head".into()))
                }
            }),
            ..FakeVcs::default()
        };
        let actual = layer_path_after(&vcs, &folder, &Revision("h2".into()), path, holds, &::source_files::DiskFileSource);
        let case = format!("{path}, holds: {holds:?}, top fails: {top_fails}, revision fails: {revision_fails}");
        assert_eq!(actual, expected.map(|text| text.map(String::from)), "{case}");
        if holds.is_none() {
            assert!(vcs.calls.borrow().is_empty(), "{case}");
        }
        assert_eq!(
            vcs.calls.borrow().iter().filter(|(name, _)| *name == "file_at_revision").cloned().collect::<Vec<_>>(),
            vec![("file_at_revision", folder.to_path_buf()); calls],
            "{case}"
        );
    }
}
