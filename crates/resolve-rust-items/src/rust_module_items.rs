//! `rust_module_items`: the items named so in a module, as Rust looks a name up there.

use std::collections::HashSet;

use crate::rust_declared_items::rust_declared_items;
use crate::rust_globbed_items::rust_globbed_items;
use resolve_rust_roots::RustModule;
use crate::rust_use_path_items::rust_use_path_items;
use resolve_rust_uses::rust_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_scope_data::RustUsePath;
use resolve_rust_context::RustCx;
use shared_model::Node;

/// How many lookups may be under way at once before the walk gives up.
const MAX_SEEN: usize = 32;

/// The items named `name` in module `m` (the fork's `rustModuleItems`): the ones it declares, else the ones its `use`s
/// of that name bring in (`pub use mutex::{Mutex, …}`, macro-wrapped as tokio's `cfg_sync! { … }` are), else the ones
/// its globs do. A `use` of the name shadows the globs in its own namespace (clap's `pub use clap_derive::ValueEnum` is
/// a derive macro, and the trait still comes in through its `pub use clap_builder::*`). An outside crate's add nothing.
/// `None` when one of them cannot be followed. `seen` holds the lookups under way, so modules that glob each other end
/// the walk. `public_only` is a glob's view from outside the module: only what it declares `pub` or passes on with
/// `pub use`.
pub(crate) fn rust_module_items(
    m: &RustModule,
    name: &str,
    cx: RustCx,
    seen: &mut HashSet<String>,
    public_only: bool,
) -> Option<Vec<Node>> {
    let block = m.block.map_or(-1, |b| b as i64);
    let key = format!("{}\0{block}\0{name}\0{}", m.file, u8::from(public_only));
    if seen.contains(&key) {
        return Some(Vec::new());
    }
    if seen.len() >= MAX_SEEN {
        return None;
    }
    let uses = rust_uses_of(&m.file, cx);
    if !uses.balanced {
        return None;
    }
    seen.insert(key.clone());
    let found = lookup(m, name, cx, seen, public_only, &uses);
    seen.remove(&key);
    found
}

fn lookup(
    m: &RustModule,
    name: &str,
    cx: RustCx,
    seen: &mut HashSet<String>,
    public_only: bool,
    uses: &resolve_scope_data::RustUses,
) -> Option<Vec<Node>> {
    let declared = rust_declared_items(m, name, cx, public_only);
    if !declared.is_empty() {
        return Some(declared);
    }
    // A `use` in a function's body binds its name there alone.
    let here = |p: &&RustUsePath| (p.is_pub || !public_only) && p.scope.is_none() && rust_block_at(&uses.blocks, p.at) == m.block;
    let mut found = Vec::new();
    for p in uses.paths.get(name).into_iter().flatten().filter(here) {
        found.extend(rust_use_path_items(&p.segs, m, cx, seen)?);
    }
    if !found.is_empty() {
        return Some(found);
    }
    let globs: Vec<RustUsePath> = uses.glob_paths.iter().filter(here).cloned().collect();
    rust_globbed_items(&globs, &|_| m.clone(), name, cx, seen)
}
