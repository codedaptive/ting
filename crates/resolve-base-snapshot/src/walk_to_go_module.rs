//! `walk_to_go_module`: the walk from a folder up to its nearest Go module.

use super::go_mod_module_path;
use super::go_mod_walk_end::GoModWalkEnd;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::{dir_of, join_path};

/// Walks from project-relative `start` (`""` = the root) up toward the root, never above it, reading each folder's
/// `go.mod` (fork 4fdda779 src/resolution/index.ts:791-805, `nearestGoModule`). Before reading a folder it asks
/// `known`; a folder `known` accepts stops the walk unread. Otherwise the walk stops at the first `go.mod` with a
/// `module` directive, or after the root. Returns where it stopped and the folders it read, in order, the stopping
/// folder included unless it was a known one.
pub fn walk_to_go_module<'a>(
    ctx: &dyn ResolutionContext,
    start: &'a str,
    mut known: impl FnMut(&str) -> bool,
) -> (GoModWalkEnd<'a>, Vec<&'a str>) {
    let mut dir = start;
    let mut walked = Vec::new();
    loop {
        if known(dir) {
            return (GoModWalkEnd::Known(dir), walked);
        }
        walked.push(dir);
        if let Some(module_path) = ctx.read_file(&join_path(dir, "go.mod")).and_then(|text| go_mod_module_path(&text)) {
            return (GoModWalkEnd::Found { dir, module_path }, walked);
        }
        if dir.is_empty() {
            return (GoModWalkEnd::Root, walked);
        }
        dir = dir_of(dir);
    }
}
