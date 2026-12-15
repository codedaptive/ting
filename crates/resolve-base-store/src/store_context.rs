//! `StoreContext`: a `ResolutionContext` over the store and the project root.

use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use super::context_memo::ContextMemo;
use super::ContextProfile;
use graph_api::{IndexRead, SyncReads};
use resolve_read_errors::ReadErrors;
use super::{MemoBounds};

/// The `ResolutionContext` a build resolves against (the fork's store-backed context): the graph reads go to the
/// graph interface, the file reads (`read_file`, `file_exists`, `is_directory`, `list_directories`) to the project
/// root on disk, indexed or not. `file_exists` answers true first for an indexed file, when it remembers them
/// (the fork's `knownFiles`, `src/resolution/index.ts`:1017-1019); on disk it answers false for a path that
/// leaves the root lexically, without resolving symlinks, and a directory counts. The other file reads are unguarded,
/// as in the fork. Build it with
/// `StoreContext::new` (or `with_memo_bounds`), one per resolution run.
///
/// Each read but `has_cobol_module` remembers its answers in a bounded per-run memo (`MemoBounds`), as the fork's
/// resolver caches its context's reads. The memos hold while only the store driver writes: it writes edges and reference rows, never
/// nodes or files, and drops the supertype answers its writes change (`forget_supertypes`), which also advances
/// `supertype_generation`, so a resolver's own supertype memo stops reusing its answers. A context kept across
/// another writer's changes to the nodes, the files or the disk may answer from before them. The context also keeps
/// the set of every distinct node name (with `MemoBounds::nodes_by_name` above 0), read once the first time a name
/// is looked up, so a name no node has costs no read by name. It is per context, so each pool worker builds its own
/// from its own reader, and it holds for the run because the store driver writes no nodes.
///
/// The trait's reads cannot fail, so a store error makes the read answer empty and is kept: the first one waits in
/// `errors.take()`, which the store driver checks after each batch. Every call and every read behind it is counted
/// in `profile`.
pub struct StoreContext<'a> {
    pub(super) store: &'a dyn IndexRead,
    pub(super) sync: &'a dyn SyncReads,
    pub(super) root: PathBuf,
    pub(super) sources: Option<&'a dyn source_api::SourceAccess>,
    /// Check for failed reads before committing the batch.
    pub errors: ReadErrors,
    pub(super) profile: Mutex<ContextProfile>,
    pub(super) memo: Mutex<ContextMemo>,
    pub(super) supertype_generation: AtomicU64,
}

impl<'a> StoreContext<'a> {
    /// Resolve module text and file presence against the same sources as the open project.
    pub fn with_sources(
        store: &'a dyn graph_api::ProjectGraph,
        root: impl Into<PathBuf>,
        sources: &'a dyn source_api::SourceAccess,
    ) -> Self {
        Self { sources: Some(sources), ..Self::new(store, root) }
    }

    /// A context over `store`, reading files under `root` (the project root the store's paths are relative to),
    /// with the default memo sizes (`MemoBounds::default()`, the fork's).
    pub fn new(store: &'a dyn graph_api::ProjectGraph, root: impl Into<PathBuf>) -> Self {
        StoreContext::with_memo_bounds(store, root, MemoBounds::default())
    }
}

impl<'a> StoreContext<'a> {
    /// A context over `store`, reading files under `root` (the project root the store's paths are relative to),
    /// its memos sized by `bounds` (`MemoBounds::none()` for none), at supertype generation 0.
    pub fn with_memo_bounds(store: &'a dyn graph_api::ProjectGraph, root: impl Into<PathBuf>, bounds: MemoBounds) -> Self {
        StoreContext {
            store,
            sync: store,
            root: root.into(),
            sources: None,
            errors: Default::default(),
            profile: Default::default(),
            memo: Mutex::new(ContextMemo::new(&bounds)),
            supertype_generation: Default::default(),
        }
    }
}

impl StoreContext<'_> {
    /// Where the project-relative `path` is on disk (`""` is the root).
    pub(super) fn disk_path(&self, path: &str) -> PathBuf {
        if path.is_empty() {
            self.root.clone()
        } else {
            self.root.join(path)
        }
    }
}
