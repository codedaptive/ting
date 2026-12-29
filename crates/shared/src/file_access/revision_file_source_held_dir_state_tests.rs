// codechi:test zit
mod integration {
    use std::path::{Path, PathBuf};

    use ccvcslib::{Revision, RevisionEntryKind::File};
    use crate::test_support::TreeVcs;
    use crate::{
        DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, HeldPaths,
        RevisionFileSource, UnnamedEntry,
    };

    struct UnreadSource;

    impl FileSource for UnreadSource {
        fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> { unimplemented!() }
        fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { unimplemented!() }
        fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { unimplemented!() }
        fn is_dir(&self, _: &Path) -> bool { false }
        fn dir_state(&self, _: &Path) -> DirState { DirState::NotRead }
        fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unimplemented!() }
        fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unimplemented!() }
        fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unimplemented!() }
        fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unimplemented!() }
    }

    #[test]
    fn a_held_path_answers_with_its_source() {
        let vcs = TreeVcs::new(&[(b"dir/run", File, b"test")]);
        let (tip, held) = (Revision("tip".into()), UnreadSource);
        let source = RevisionFileSource::new(&vcs, Path::new("/repo"), Some(&tip), Some(HeldPaths {
            source: &held,
            is_held: &|p| p == "dir",
        }));
        assert_eq!(source.dir_state(Path::new("/repo/dir")), DirState::NotRead, "held");
        assert_eq!(source.dir_state(Path::new("/other")), DirState::NotRead, "outside the root, held source");
    }
}
