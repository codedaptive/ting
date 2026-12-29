use std::collections::BTreeSet;

use super::{LayerHeld, LayerReach, ScopedResolutionContext};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use ::resolve_base::context::{MemoryContext, ResolutionContext};

struct DirectorySource;

impl ::shared::FileSource for DirectorySource {
    fn read_files(&self, _: &[::shared::FileRequest], _: u64) -> Vec<Result<::shared::FileRead, ::shared::FileSourceError>> { unreachable!() }
    fn list_directory(&self, _: &std::path::Path) -> Result<::shared::DirListing, ::shared::FileSourceError> { unreachable!() }
    fn unnamed_paths(&self, _: &std::path::Path) -> Result<Vec<(::shared::UnnamedEntry, std::path::PathBuf)>, ::shared::FileSourceError> { unreachable!() }
    fn is_dir(&self, path: &std::path::Path) -> bool { self.dir_state(path) == ::shared::DirState::Dir }
    fn dir_state(&self, path: &std::path::Path) -> ::shared::DirState {
        match path.file_name().and_then(|name| name.to_str()) {
            Some("dir") => ::shared::DirState::Dir,
            Some("unread") => ::shared::DirState::NotRead,
            _ => ::shared::DirState::NotDir,
        }
    }
    fn canonicalize(&self, _: &std::path::Path) -> Result<std::path::PathBuf, ::shared::FileSourceError> { unreachable!() }
    fn metadata(&self, _: &std::path::Path) -> Result<::shared::FileMetadata, ::shared::FileSourceError> { unreachable!() }
    fn symlink_metadata(&self, _: &std::path::Path) -> Result<::shared::FileMetadata, ::shared::FileSourceError> { unreachable!() }
    fn read_link(&self, _: &std::path::Path) -> Result<std::path::PathBuf, ::shared::FileSourceError> { unreachable!() }
}

#[test]
fn zut_scoped_context_forwards_directory_states() {
    use ::resolve_base::context::ColdContext;
    use ::shared::DirState;
    let inner = ColdContext::with_source(std::path::Path::new("/project"), &[], &[], &[], &[], std::sync::Arc::new(DirectorySource));
    let held = LayerHeld::new(&inner, &BTreeSet::new());
    let ctx = ScopedResolutionContext::new(&inner, &held, &LayerReach::default());
    for (path, expected) in [("dir", DirState::Dir), ("missing", DirState::NotDir), ("unread", DirState::NotRead)] {
        assert_eq!(ctx.dir_state(path), expected, "{path}");
    }
}

#[test]
fn layer_limits_file_enumeration_but_not_direct_or_stem_reads() {
    let mut inner = MemoryContext::default();
    inner.add_file("a.ts", "class A {}");
    inner.add_file("b.ts", "class B {}");
    inner.add_file("c.ts", "");
    inner.add_file("d.ts", "");
    let held = LayerHeld::new(&inner, &BTreeSet::from(["b.ts".into(), "gone.ts".into()]));
    let reach = LayerReach {
        files: vec!["d.ts".into(), "b.ts".into()],
        nodes: vec![node("C", NodeKind::Class, "C", "C", "c.ts", Language::Typescript, 1)],
    };
    let ctx = ScopedResolutionContext::new(&inner, &held, &reach);
    assert_eq!(ctx.get_all_files(), ["b.ts", "c.ts", "d.ts"]);
    assert_eq!(ctx.read_file("a.ts").as_deref(), Some("class A {}"));
    assert_eq!(ctx.indexed_files_by_stem("a"), ["a.ts"]);
}
