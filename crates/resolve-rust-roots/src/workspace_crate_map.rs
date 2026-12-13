//! `workspace_crate_map`: the Cargo workspace's crate names and member directories, for callers outside the crate.

use resolve_rust_context::cargo_workspace_crate_map;
use resolve_scope_data::RustMemo;
use resolve_rust_context::RustCx;
use resolve_base_model::context::ResolutionContext;

/// The Cargo workspace's crate-name -> member-directory pairs, the same pairs `cargo_workspace_crate_map` gives: each
/// member keyed by its crate name alone (the `[lib]` name when set, else the package name with `-` as `_`), in
/// discovery order, a later member with the same crate name taking the pair's place; empty without a root
/// `Cargo.toml`. The public entry for callers outside the crate (meant for the tools crates' `tool-suspects`), which
/// have no `RustCx`. The memo is local, so each call reads the manifests afresh; the Vec is owned because nothing else
/// shares the local memo's `Arc`.
pub fn workspace_crate_map(ctx: &dyn ResolutionContext) -> Vec<(String, String)> {
    let memo = RustMemo::default();
    cargo_workspace_crate_map(RustCx { ctx, memo: &memo }).to_vec()
}
