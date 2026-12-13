//! `rust_declaring_parent`: one step up a module path, a module's name and the module whose `mod` declares it.

use resolve_rust_roots::rust_file_module;
use resolve_rust_layout::rust_join;
use resolve_rust_roots::RustModule;
use crate::rust_module_at::rust_module_at;
use resolve_rust_layout::rust_parent_dir;
use resolve_rust_context::rust_path_claim;
use crate::rust_super_module::rust_super_module;
use resolve_rust_context::rust_uses_of;
use resolve_scope_data::RustModBlock;
use resolve_rust_context::RustCx;

/// How many directories above a file's own the walk tries for an owner whose inline modules lead down to it;
/// `rust_placed_by_name` counts the file's own among its four.
const OWNER_LEVELS: usize = 4;

/// The last segment of a `/`-separated path.
fn base_name(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

/// The files that may declare a module of directory `d`'s children, in `rust_super_module`'s order.
fn owners_of(d: &str) -> Vec<String> {
    let mut files = vec![rust_join(d, "mod.rs")];
    if !d.is_empty() {
        files.push(format!("{d}.rs"));
    }
    files.extend([rust_join(d, "lib.rs"), rust_join(d, "main.rs")]);
    files
}

/// The index of the inline module reached through `names` (outermost first) from the file's top level.
fn block_chain(blocks: &[RustModBlock], names: &[&str]) -> Option<usize> {
    (0..blocks.len()).find(|&i| {
        let mut b = Some(i);
        for name in names.iter().rev() {
            match b.and_then(|j| blocks.get(j)) {
                Some(x) if x.name == *name => b = x.parent,
                _ => return false,
            }
        }
        b.is_none()
    })
}

/// The inline module of a file above directory `d` that declares `mod name;`, where the inline names lead down to
/// `d` (`mod a { pub mod b; }` in `src/lib.rs` for `src/a/b.rs`).
fn inline_owner(d: &str, name: &str, cx: RustCx) -> Option<RustModule> {
    let mut names = vec![base_name(d)];
    let mut owner_dir = rust_parent_dir(d);
    for _ in 0..OWNER_LEVELS {
        for owner in owners_of(owner_dir).into_iter().filter(|f| cx.ctx.file_exists(f)) {
            let uses = rust_uses_of(&owner, cx);
            if let Some(block) = block_chain(&uses.blocks, &names).filter(|_| uses.plain_mods.contains(name)) {
                return Some(RustModule { file: owner, dir: d.to_string(), block: Some(block), root: false, alt: None });
            }
        }
        if owner_dir.is_empty() {
            break;
        }
        names.insert(0, base_name(owner_dir));
        owner_dir = rust_parent_dir(owner_dir);
    }
    None
}

/// The module that declares the file module of directory `dir` named `name`: the first existing owner of its parent
/// directory whose plain `mod` declarations name it, else an inline module above that does, else the first existing
/// owner; when none exists, `<parent dir>.rs`, where its 2018 `mod` declaration goes, on disk or not.
fn file_parent(dir: &str, name: &str, cx: RustCx) -> Option<RustModule> {
    let d = rust_parent_dir(dir);
    let existing: Vec<String> = owners_of(d).into_iter().filter(|f| cx.ctx.file_exists(f)).collect();
    if let Some(f) = existing.iter().find(|f| rust_uses_of(f, cx).plain_mods.contains(name)) {
        return Some(rust_file_module(f, cx));
    }
    if let Some(owner) = inline_owner(d, name, cx) {
        return Some(owner);
    }
    match existing.first() {
        Some(f) => Some(rust_file_module(f, cx)),
        None => (!d.is_empty()).then(|| rust_file_module(&format!("{d}.rs"), cx)),
    }
}

/// `m`'s name and the module that declares it: an inline module's block name and its enclosing module; a file one
/// `#[path]` loads, the declaration's name and the module it is written in; another file's module, the last segment
/// of its directory and the owner `file_parent` picks. `None` for a crate root, and when nothing can declare it.
pub(crate) fn rust_declaring_parent(m: &RustModule, cx: RustCx) -> Option<(String, RustModule)> {
    if let Some(block) = m.block {
        let name = rust_uses_of(&m.file, cx).blocks.get(block)?.name.clone();
        return Some((name, rust_super_module(m, cx)?));
    }
    if let Some(claim) = rust_path_claim(&m.file, cx) {
        let parent = rust_module_at(&claim.file, claim.at, cx);
        return Some((claim.name, parent));
    }
    if m.root {
        return None;
    }
    let name = base_name(&m.dir);
    Some((name.to_string(), file_parent(&m.dir, name, cx)?))
}
