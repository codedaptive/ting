//! `rust_visible_use_at`: the `use`s that bind a name at an offset, as Rust scopes them.

use crate::rust_visible_use::RustVisibleUse;
use resolve_rust_uses::rust_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_scope_data::RustUsePath;
use resolve_rust_context::RustCx;

/// The `use`s that bind `name` at `offset` of `file_path` (the fork's `rustVisibleUse`): those of the innermost block
/// around it (a function's body, a block in one), else those of the module it is written in, at the file's top level
/// or in an inline `mod`, whose `use`s neither the modules around it nor those inside it see. `None` when none binds
/// it there, or the file's braces don't close.
pub fn rust_visible_use_at(name: &str, file_path: &str, offset: usize, cx: RustCx) -> Option<RustVisibleUse> {
    let uses = rust_uses_of(file_path, cx);
    let project = uses.paths.get(name);
    let std = uses.std_paths.get(name);
    if (project.is_none() && std.is_none()) || !uses.balanced {
        return None;
    }
    let module = rust_block_at(&uses.blocks, offset);
    let mut best: Option<RustVisibleUse> = None;
    let mut take = |p: &RustUsePath, is_std: bool| {
        if p.scope.is_some_and(|s| offset <= s.open || offset >= s.close) {
            return;
        }
        if rust_block_at(&uses.blocks, p.at) != module {
            return;
        }
        let block = p.scope.map(|s| s.open);
        // A block's `{` is later than any block around it: the innermost has the greatest offset; `None` is the least.
        match &best {
            Some(b) if block < b.block => return,
            Some(b) if block == b.block => {}
            _ => best = Some(RustVisibleUse { paths: Vec::new(), std: Vec::new(), block }),
        }
        if let Some(b) = best.as_mut() {
            if is_std { b.std.push(p.clone()) } else { b.paths.push(p.clone()) }
        }
    };
    for p in project.into_iter().flatten() {
        take(p, false);
    }
    for p in std.into_iter().flatten() {
        take(p, true);
    }
    best
}
