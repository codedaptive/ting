//! `rust_module_within`: is a module another, or one declared inside it?

use resolve_rust_roots::RustModule;
use crate::rust_module_at::rust_module_at;
use resolve_rust_context::rust_path_claim;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;

/// How many `#[path]` claims the check follows up from `inner`, as the fork does.
const MAX_CLAIMS: usize = 8;

/// Whether module `inner` is `outer` or one declared inside it, inline or in a file below its directory, or in a file
/// a `#[path]` declared inside it loads (fork 4fdda779 name-matcher.ts:10609-10620).
pub fn rust_module_within(inner: &RustModule, outer: &RustModule, cx: RustCx) -> bool {
    within(inner, outer, cx, 0)
}

/// `rust_module_within`, `depth` claims into the walk up.
fn within(inner: &RustModule, outer: &RustModule, cx: RustCx, depth: usize) -> bool {
    if inner.file == outer.file {
        let blocks = &rust_uses_of(&inner.file, cx).blocks;
        let mut b = inner.block;
        loop {
            if b == outer.block {
                return true;
            }
            match b {
                None => return false,
                Some(i) => b = blocks.get(i).and_then(|x| x.parent),
            }
        }
    }
    let prefix = if outer.dir.is_empty() { String::new() } else { format!("{}/", outer.dir) };
    if inner.file.starts_with(&prefix) && !(outer.dir.is_empty() && outer.block.is_some()) {
        return true;
    }
    if inner.block.is_some() || depth >= MAX_CLAIMS {
        return false;
    }
    rust_path_claim(&inner.file, cx)
        .is_some_and(|claim| within(&rust_module_at(&claim.file, claim.at, cx), outer, cx, depth + 1))
}
