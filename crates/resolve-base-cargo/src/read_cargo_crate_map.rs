//! `read_cargo_crate_map`: a workspace's crate names and the member directories they are in.

use super::expand_rust_members::expand_rust_members;
use super::parse_crate_name::parse_crate_name;
use super::parse_workspace_members::parse_workspace_members;
use resolve_base_model::context::ResolutionContext;

/// The workspace crate map: each member's crate name (`parse_crate_name`: its `[lib]` name, else its package name with
/// `-` as `_`) mapped to the member directory, and no other spelling, since a crate resolves only by that name. Members
/// follow the five-level picomatch DFS of the fork's `readCargoWorkspaceCrateMap` (frameworks/cargo-workspace.ts:259
/// at 4fdda779), in discovery order; a later member with the same crate name replaces the directory in place.
/// Members with a missing manifest or no crate name are skipped. Empty without a root manifest.
pub fn read_cargo_crate_map(ctx: &dyn ResolutionContext) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let root = ctx.read_file("Cargo.toml").unwrap_or_default();
    for dir in expand_rust_members(&parse_workspace_members(&root), ctx) {
        let Some(name) = ctx.read_file(&format!("{dir}/Cargo.toml")).and_then(|t| parse_crate_name(&t)) else {
            continue;
        };
        match out.iter_mut().find(|(k, _)| *k == name) {
            Some(entry) => entry.1 = dir,
            None => out.push((name, dir)),
        }
    }
    out
}
