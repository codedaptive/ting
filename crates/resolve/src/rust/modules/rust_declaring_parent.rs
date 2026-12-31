//! `rust_declaring_parent`: one step up a module path, a module's name and the module whose `mod` declares it.

use super::rust_file_module::rust_file_module;
use super::rust_join::rust_join;
use super::rust_module::RustModule;
use super::rust_module_at::rust_module_at;
use super::rust_parent_dir::rust_parent_dir;
use super::rust_path_claim::rust_path_claim;
use super::rust_super_module::rust_super_module;
use crate::rust::uses::{rust_uses_of, RustModBlock};
use crate::rust::RustCx;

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

fn file_parent(dir: &str, name: &str, cx: RustCx) -> Option<RustModule> {
    let d = rust_parent_dir(dir);
    let mut first = None;
    for owner in owners_of(d).into_iter().filter(|f| cx.ctx.file_exists(f)) {
        if rust_uses_of(&owner, cx).plain_mods.contains(name) {
            return Some(rust_file_module(&owner, cx));
        }
        first.get_or_insert(owner);
    }
    if let Some(owner) = inline_owner(d, name, cx) {
        return Some(owner);
    }
    match first {
        Some(f) => Some(rust_file_module(&f, cx)),
        None => (!d.is_empty()).then(|| rust_file_module(&format!("{d}.rs"), cx)),
    }
}

pub(crate) fn rust_declaring_parent(m: &RustModule, cx: RustCx) -> Option<(String, RustModule)> {
    if let Some(block) = m.block {
        let name = rust_uses_of(&m.file, cx).blocks.get(block)?.name.clone();
        return Some((name, rust_super_module(m, cx)?));
    }
    if let Some(claim) = rust_path_claim(&m.file, cx) {
        if !cx.ctx.file_exists(&claim.file) {
            return None;
        }
        return Some((claim.name, rust_module_at(&claim.file, claim.at, cx)));
    }
    if m.root {
        return None;
    }
    let name = base_name(&m.dir);
    Some((name.to_string(), file_parent(&m.dir, name, cx)?))
}
