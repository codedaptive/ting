use super::detection_probe_context::DetectionProbeContext;
use ::resolve_base::context::{ColdContext, ResolutionContext};
use ::shared::{DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct DirectorySource;

impl FileSource for DirectorySource {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> { unreachable!() }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { unreachable!() }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { unreachable!() }
    fn is_dir(&self, path: &Path) -> bool { self.dir_state(path) == DirState::Dir }
    fn dir_state(&self, path: &Path) -> DirState {
        match path.file_name().and_then(|name| name.to_str()) {
            Some("dir") => DirState::Dir,
            Some("unread") => DirState::NotRead,
            _ => DirState::NotDir,
        }
    }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unreachable!() }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unreachable!() }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unreachable!() }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unreachable!() }
}

#[test]
fn zut_detection_probe_records_directory_evidence() {
    let inner = ColdContext::with_source(Path::new("/project"), &[], &[], &[], &[], Arc::new(DirectorySource));
    for (path, state, directory, unread) in [
        ("dir", DirState::Dir, true, false),
        ("missing", DirState::NotDir, false, false),
        ("unread", DirState::NotRead, false, true),
    ] {
        let probe = DetectionProbeContext::new(&inner);
        assert!(!probe.unread(), "{path}: initial state");
        assert_eq!(probe.dir_state(path), state, "{path}: state");
        assert_eq!(probe.unread(), unread, "{path}: state probe");

        let probe = DetectionProbeContext::new(&inner);
        assert_eq!(probe.is_directory(path), directory, "{path}: directory");
        assert_eq!(probe.unread(), unread, "{path}: boolean probe");
        assert!(probe.is_directory("dir"));
        assert_eq!(probe.unread(), unread, "{path}: later known probe");
    }
}
