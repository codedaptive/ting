// codechi:test zut
use std::path::{Path, PathBuf};

use super::config_before_context::ConfigBeforeContext;
use ::repo_state::{fake_vcs::FakeVcs, Revision, RevisionEntry, RevisionEntryKind, Vcs, VcsError};
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::{DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use crate::index::DetectionContext;

struct DirectorySource(DirState);

impl FileSource for DirectorySource {
    fn read_files(&self, requests: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> {
        requests.iter().map(|_| Err(FileSourceError::NotFound)).collect()
    }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { Err(FileSourceError::NotFound) }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { Ok(Vec::new()) }
    fn is_dir(&self, _: &Path) -> bool { self.0 == DirState::Dir }
    fn dir_state(&self, _: &Path) -> DirState { self.0 }
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> { Ok(path.to_path_buf()) }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { Err(FileSourceError::NotFound) }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { Err(FileSourceError::NotFound) }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { Err(FileSourceError::NotFound) }
}

#[test]
fn detection_context_preserves_directory_state() {
    for state in [DirState::Dir, DirState::NotDir, DirState::NotRead] {
        let source = DirectorySource(state);
        let after = DetectionContext::new(Path::new("/repo"), &[], &source);
        assert_eq!(after.dir_state("members"), state, "{state:?}");
    }
}

#[test]
fn config_before_context_preserves_directory_state() {
    for state in [DirState::Dir, DirState::NotDir, DirState::NotRead] {
        let source = DirectorySource(state);
        let after = DetectionContext::new(Path::new("/repo"), &[], &source);
        let before = ConfigBeforeContext::new(&after, None, Path::new("/repo"), Revision("old".into()), &[]);
        assert_eq!(before.dir_state("members"), state, "{state:?}");
    }
}

#[test]
fn reads_changed_configs_and_merges_revision_directories_once() {
    let mut after = MemoryContext::default();
    after.add_disk_file("Cargo.toml", "current");
    after.add_disk_file("members/new/Cargo.toml", "added");
    after.add_disk_file("members/both/Cargo.toml", "unchanged");
    let changed = ["Cargo.toml".into(), "members/new/Cargo.toml".into()];
    let vcs = FakeVcs {
        working_copy_root: Box::new(|_| Ok("/repo".into())),
        file_at_revision: Box::new(|dir, rev, path| {
            assert_eq!(dir, Path::new("/repo/project"));
            assert_eq!(rev.0, "old");
            Ok((path == "Cargo.toml").then(|| "recorded".into()))
        }),
        files_at_revision: Box::new(|dir, rev| {
            assert_eq!(dir, Path::new("/repo"));
            assert_eq!(rev.0, "old");
            Ok([
                "project/members/gone/src/lib.rs",
                "project/members/both/Cargo.toml",
                "other/members/outside/Cargo.toml",
            ]
            .map(|path| RevisionEntry::new(RevisionEntryKind::File, "blob", path))
            .into())
        }),
        ..FakeVcs::default()
    };
    let git: Option<&dyn Vcs> = Some(&vcs);
    for (case, source, stamp, path, expected) in [
        ("changed", git, "old", "Cargo.toml", Some("recorded")),
        ("new", git, "old", "members/new/Cargo.toml", None),
        (
            "unchanged",
            git,
            "old",
            "members/both/Cargo.toml",
            Some("unchanged"),
        ),
        ("no vcs", None, "old", "Cargo.toml", None),
        ("empty revision", git, "", "Cargo.toml", None),
    ] {
        let before = ConfigBeforeContext::new(
            &after,
            source,
            Path::new("/repo/project"),
            Revision(stamp.into()),
            &changed,
        );
        assert_eq!(before.read_file(path).as_deref(), expected, "{case}");
    }
    let unavailable = FakeVcs {
        working_copy_root: Box::new(|_| Ok("/repo".into())),
        files_at_revision: Box::new(|_, _| Err(VcsError::Unavailable)),
        ..FakeVcs::default()
    };
    for (source, failed, members, gone) in [
        (&vcs, false, vec!["both", "gone", "new"], vec!["src"]),
        (&unavailable, true, vec!["both", "new"], vec![]),
    ] {
        let before = ConfigBeforeContext::new(
            &after,
            Some(source),
            Path::new("/repo/project"),
            Revision("old".into()),
            &changed,
        );
        let listings = || {
            let calls = source.calls.borrow();
            calls
                .iter()
                .filter(|(name, _)| *name == "files_at_revision")
                .count()
        };
        assert!(!before.listing_failed());
        assert_eq!(listings(), 0);
        for (dir, expected) in [
            ("", vec!["members"]),
            ("members", members),
            ("members/gone", gone),
        ] {
            assert_eq!(before.list_directories(dir), expected, "{dir}");
            assert_eq!(before.listing_failed(), failed, "{dir}");
        }
        assert_eq!(listings(), 1);
    }
}
