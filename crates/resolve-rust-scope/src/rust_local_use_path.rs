//! `rust_local_use_path`: a Rust path whose head a block-local `use` binds, as the path that `use` names.

use std::collections::HashSet;

use crate::rust_scopes_of::rust_scopes_of;
use resolve_rust_items::rust_visible_use_at;
use resolve_rust_items::RustVisibleUse;
use resolve_rust_blocks::rust_inner_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;

/// Whether a `use` of the standard library alone binds the head there (name-matcher.ts:11191, 11216).
fn is_std_only(bound: Option<&RustVisibleUse>) -> bool {
    bound.is_some_and(|u| !u.std.is_empty() && u.paths.is_empty())
}

/// Whether a `mod` named `head` is declared in a block (a function's body, a block in one) of the module
/// `module_block`, opening after `after` and holding `at` (the fork's `modAround`, name-matcher.ts:11199-11200). The
/// block around a `mod` is the innermost one holding its `{`, unless that is its module's own.
fn is_mod_around(head: &str, file_path: &str, module_block: Option<usize>, after: Option<usize>, at: usize, cx: RustCx) -> bool {
    let uses = rust_uses_of(file_path, cx);
    let Some(scopes) = rust_scopes_of(file_path, cx) else {
        return false;
    };
    let module_open = module_block.map(|i| uses.blocks[i].open);
    uses.blocks.iter().filter(|b| b.name == head && b.parent == module_block).any(|b| {
        rust_inner_block_at(&scopes, b.open).is_some_and(|(open, close)| {
            Some(open) != module_open && after.is_none_or(|a| open > a) && open < at && at < close
        })
    })
}

/// The path `segs`, written at `offset` of `file_path` in the module `module_block` with a bare head (not `crate`,
/// `self` or `super`), as Rust reads it there (the fork's `rustPathTarget`, name-matcher.ts:11189-11222). With
/// `expand`, while a `use` in a block around the position read binds the head, the head is replaced by that `use`'s
/// path (`use crate::b as a;` makes `a::take` `crate::b::take`) and the next head is read at that `use`, until the head
/// is `crate`, `self` or `super` or a module's own `use` (or none) binds it. `None` (the path names no project item)
/// when the standard library alone binds a head; when a block `use` binds it with no project path, with paths that
/// disagree, or in a cycle; and when a `mod` of the head's name is declared in a block around the position read.
pub fn rust_local_use_path(
    mut segs: Vec<String>,
    file_path: &str,
    offset: usize,
    module_block: Option<usize>,
    expand: bool,
    cx: RustCx,
) -> Option<Vec<String>> {
    let mut bound = rust_visible_use_at(&segs[0], file_path, offset, cx);
    if is_std_only(bound.as_ref()) {
        return None;
    }
    let mut at = offset;
    // name-matcher.ts:11201-11218: follow block-local uses, each read at its own `use`.
    let mut seen = HashSet::new();
    while let Some(local) = bound.filter(|u| expand && u.block.is_some()) {
        // name-matcher.ts:11204: a nearer block `mod` of the head's name stops the walk.
        if is_mod_around(&segs[0], file_path, module_block, local.block, at, cx) {
            break;
        }
        let via = local.paths.first()?;
        // name-matcher.ts:11207-11208: paths that disagree, or a (head, use) pair seen before, refuse.
        if !seen.insert((segs[0].clone(), via.at)) || local.paths.iter().any(|p| p.segs != via.segs) {
            return None;
        }
        segs.splice(..1, via.segs.iter().cloned());
        at = via.at;
        if matches!(segs[0].as_str(), "crate" | "self" | "super") {
            break;
        }
        bound = rust_visible_use_at(&segs[0], file_path, at, cx);
        if is_std_only(bound.as_ref()) {
            return None;
        }
    }
    // name-matcher.ts:11219-11221: a `mod` in a block around the position read is that block's alone.
    (!is_mod_around(&segs[0], file_path, module_block, None, at, cx)).then_some(segs)
}
