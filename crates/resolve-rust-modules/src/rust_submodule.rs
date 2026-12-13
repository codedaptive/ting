//! `rust_submodule`: the module a module declares under a name.

use std::collections::BTreeSet;

use resolve_rust_layout::rust_join;
use resolve_rust_roots::RustModule;
use resolve_rust_layout::rust_parent_dir;
use resolve_rust_context::rust_path_decls_in;
use crate::rust_walk_modules::rust_walk_modules;
use resolve_rust_roots::Walked;
use resolve_rust_uses::rust_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;

/// How many `pub use` hops the walk follows through re-exported modules.
const MAX_DEPTH: usize = 8;

/// The module `name` that `m` declares (fork 4fdda779 name-matcher.ts:10404-10420): one a `#[path]` puts elsewhere
/// is the file it names when `m`'s declarations of it all name that one existing file, whatever else loads the file
/// too (a helper several tests load is each test's); else inline (`mod name { … }`), else `<name>.rs` or
/// `<name>/mod.rs` in its directory, else one it passes on under that name (dioxus's `pub use dioxus_hooks as
/// hooks;`). `None` for a `#[path]` one a `cfg_attr` sets, whose file is missing or that names several files, as for
/// one with no file.
pub fn rust_submodule(m: &RustModule, name: &str, cx: RustCx, depth: usize) -> Option<RustModule> {
    let dir = rust_join(&m.dir, name);
    let layout = rust_uses_of(&m.file, cx);
    if layout.path_mods.contains(name) {
        return path_submodule(m, name, cx);
    }
    if let Some(i) = layout.blocks.iter().position(|b| b.name == name && b.parent == m.block) {
        return Some(RustModule { file: m.file.clone(), dir, block: Some(i), root: false, alt: None });
    }
    for file in [format!("{dir}.rs"), format!("{dir}/mod.rs")] {
        if cx.ctx.file_exists(&file) {
            return Some(RustModule { file, dir, block: None, root: false, alt: None });
        }
    }
    if depth >= MAX_DEPTH {
        return None;
    }
    let paths = layout.paths.get(name)?;
    paths
        .iter()
        .filter(|p| p.scope.is_none() && rust_block_at(&layout.blocks, p.at) == m.block)
        .find_map(|p| match rust_walk_modules(&p.segs, m, cx, depth + 1) {
            Some(Walked::Module(passed)) => Some(passed),
            _ => None,
        })
}

/// The file the `#[path]` declarations of `name` in `m`'s own block load, when they load exactly one existing file.
/// Several distinct files (tokio's `process::imp` is `unix/mod.rs` or `windows.rs` by cfg) give `None`: the fork's
/// cfg choices that keep each alternative (rustCfgChoice :10436-10438, rustCfgChoiceItems :10565) are not ported.
fn path_submodule(m: &RustModule, name: &str, cx: RustCx) -> Option<RustModule> {
    let blocks = &rust_uses_of(&m.file, cx).blocks;
    let mut files = BTreeSet::new();
    for d in rust_path_decls_in(&m.file, cx).iter().filter(|d| d.name == name && rust_block_at(blocks, d.at) == m.block) {
        let target = d.target.as_ref().filter(|t| cx.ctx.file_exists(t))?;
        files.insert(target.clone());
    }
    if files.len() != 1 {
        return None;
    }
    let file = files.pop_first()?;
    let dir = rust_parent_dir(&file).to_string();
    Some(RustModule { file, dir, block: None, root: false, alt: None })
}
