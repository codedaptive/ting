//! `RustMemo`: Rust scope and receiver evidence and decisions, kept for one resolver.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use resolve_rust_cargo::RustCrateGraph;
use resolve_rust_layout::RustPathDecl;
use resolve_rust_layout::RustUseBinding;
use resolve_rust_blocks::RustScopes;
use resolve_rust_uses::RustUses;
use ::resolve_base::memo::Memo;
use crate::is_visible_target_with_rust::is_visible_target_with_rust;
use ::resolve_base::context::ResolutionContext;
use resolve_go_memo::GoMemo;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// The fork's per-context `WeakMap` memos of the Rust rules (`RUST_CRATES`, `RUST_CRATE_GRAPHS`, `RUST_USES`,
/// `RUST_SCOPES`, `RUST_USE_PATHS`, `RUST_USE_ITEMS`, `RUST_VISIBLE_ITEMS`, `RUST_GLOB_ITEMS`, `RUST_PATH_TARGETS`,
/// `RUST_PATH_DECLS`, `RUST_PATH_LOADS`, `RUST_PATH_LOADERS`, `RUST_FILES_BY_DIR`, `RUST_SCOPED_REFS`),
/// plus typed-reference marks and receiver chains, one per resolver (fork at 4fdda779): `clear` drops them when
/// the graph changes.
/// A memo serves one context. Unlike the fork's 64-file `RUST_SCOPES`, read files are kept for the resolver's life.
#[derive(Debug, Default)]
pub struct RustMemo {
    /// The workspace's crate names → member directories, under the key `""`.
    pub(crate) crate_map: Memo<Arc<Vec<(String, String)>>>,
    /// The project's crate graph, under the key `""`.
    pub(crate) graph: Memo<Arc<RustCrateGraph>>,
    /// The project's own crate names (`project`) and the crates its manifests depend on (`dependencies`).
    pub(crate) crate_names: Memo<Arc<BTreeSet<String>>>,
    /// Per file: its `use`s and inline modules.
    pub(crate) uses: Memo<Arc<RustUses>>,
    /// Per file: its lines as written (`None` for a file that cannot be read).
    pub(crate) lines: Memo<Option<Arc<[String]>>>,
    /// Per file: each file it pastes in with `include!("…")`, normalized, and the inline module the `include!` is in.
    pub includes: Memo<Arc<Vec<(String, Option<usize>)>>>,
    /// Per file: its blocks, functions and bindings (`None` for a file that cannot be read).
    pub scopes: Memo<Option<Arc<RustScopes>>>,
    /// Per file: each name its `use`s bind → the paths, in written order (`None` for a file that cannot be read);
    /// the fork's `RUST_USE_PATHS`. Unlike the fork's 256-file cap, read files are kept for the resolver's life.
    pub use_bindings: Memo<Option<Arc<HashMap<String, Vec<RustUseBinding>>>>>,
    /// Discovery-ordered, deduplicated IDs from a name's uses/globs (per file/block), including on cache hits;
    /// `None` when they cannot be followed.
    pub item_ids: Memo<Option<Arc<Vec<String>>>>,
    /// Per file, module and path: the id of the item a path names.
    pub path_targets: Memo<Option<String>>,
    /// Per file: its own `#[path = "…"] mod name;` declarations. This and the next three fields are the fork's
    /// `RUST_PATH_DECLS`, `RUST_PATH_LOADS`, `RUST_PATH_LOADERS` and `RUST_FILES_BY_DIR` (name-matcher.ts:10100-10103).
    pub(crate) path_decls: Memo<Arc<Vec<RustPathDecl>>>,
    /// Each file a project `#[path]` loads → the declarations that load it, under the key `""`.
    pub(crate) path_loads: Memo<Arc<HashMap<String, Vec<RustPathDecl>>>>,
    /// Per file: the `#[path]` declarations that load it (none for a file the regular rules place).
    pub(crate) path_loaders: Memo<Arc<Vec<RustPathDecl>>>,
    /// Each directory → the project's Rust files directly in it, under the key `""`.
    pub(crate) files_by_dir: Memo<Arc<HashMap<String, Arc<Vec<String>>>>>,
    /// The references `match_rust_use_bound_name` answered from the scope around them, by `scoped_key`.
    pub scoped: Mutex<HashSet<String>>,
    /// Successful decisions requiring typed visibility, keyed by the normalized reference's identity.
    pub typed: Mutex<HashSet<String>>,
    /// Receiver links retained when the driver resolves a chained call by its bare name.
    pub chains: Memo<Vec<String>>,
}

impl RustMemo {
    /// Forget everything read and worked out so far (the graph or the files changed).
    pub fn clear(&mut self) {
        *self = RustMemo::default();
    }
}

impl RustMemo {
    /// The driver's visibility check, reading this run's Rust marks and Go package memo.
    pub fn is_visible_target(
        &self,
        candidate: &Node,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        go: &GoMemo,
    ) -> bool {
        is_visible_target_with_rust(candidate, r, ctx, self, go)
    }
}
