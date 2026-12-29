// codechi:test zit
use super::{test_support::Stub, FrameworkRegistry};
use ::resolve_base::context::MemoryContext;
use std::sync::Arc;
use std::path::{Path, PathBuf};
use ::resolve_base::context::{ColdContext, ResolutionContext};
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::{DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use super::FrameworkResolver;
use crate::rust::RustMemo;

pub(super) struct DirectorySource;

impl FileSource for DirectorySource {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> { panic!("unexpected read") }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { panic!("unexpected listing") }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { panic!("unexpected listing") }
    fn is_dir(&self, path: &Path) -> bool { path.ends_with("dir") }
    fn dir_state(&self, path: &Path) -> DirState {
        match path.file_name().and_then(|name| name.to_str()) {
            Some("dir") => DirState::Dir,
            Some("unread") => DirState::NotRead,
            _ => DirState::NotDir,
        }
    }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected canonicalize") }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("unexpected metadata") }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("unexpected metadata") }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected link") }
}

struct ProbeDetector { path: &'static str, direct: bool }

impl FrameworkResolver for ProbeDetector {
    fn name(&self) -> &str { "probe" }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        if self.direct { let _ = ctx.dir_state(self.path); } else { let _ = ctx.is_directory(self.path); }
        Ok(true)
    }
    fn resolve(&self, _: &UnresolvedRef, _: &dyn ResolutionContext, _: &RustMemo) -> Option<ResolvedRef> { None }
}

#[test]
fn zut_detect_report_keeps_order_and_reports_only_observed_unread() {
    let ctx = ColdContext::with_source(Path::new("/p/root"), &[], &[], &[], &[], Arc::new(DirectorySource));
    for (path, direct, expected, unread) in [
        ("dir", false, vec!["first", "probe", "last"], false),
        ("missing", false, vec!["first", "probe", "last"], false),
        ("unread", false, vec!["first", "last"], true),
        ("unread", true, vec!["first", "last"], true),
    ] {
        let mut registry = FrameworkRegistry { resolvers: Vec::new() };
        registry.register(Arc::new(Stub { name: "first", ..Default::default() }));
        registry.register(Arc::new(ProbeDetector { path, direct }));
        registry.register(Arc::new(Stub { name: "broken", detection: Err("error".into()), ..Default::default() }));
        registry.register(Arc::new(Stub { name: "absent", detection: Ok(false), ..Default::default() }));
        registry.register(Arc::new(Stub { name: "last", ..Default::default() }));
        let (detected, reported_unread) = registry.detect_report(&ctx);
        assert_eq!(detected.iter().map(|item| item.name()).collect::<Vec<_>>(), expected, "{path} direct={direct}");
        assert_eq!(reported_unread, unread, "{path} direct={direct}");
    }
}

#[test]
fn failed_detection_is_isolated_without_reordering_successes() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "first",
        ..Default::default()
    }));
    registry.register(Arc::new(Stub {
        name: "broken",
        detection: Err("unread manifest".into()),
        ..Default::default()
    }));
    registry.register(Arc::new(Stub {
        name: "absent",
        detection: Ok(false),
        ..Default::default()
    }));
    registry.register(Arc::new(Stub {
        name: "last",
        ..Default::default()
    }));
    assert_eq!(
        registry
            .detect(&MemoryContext::default())
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["first", "last"]
    );
}
