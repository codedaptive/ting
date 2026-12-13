//! `rust_walk_modules`: the module the segments of a path walk to.

use resolve_rust_roots::rust_crate_root_module;
use crate::rust_lib_module::rust_lib_module;
use resolve_rust_roots::RustModule;
use crate::rust_submodule::rust_submodule;
use crate::rust_super_module::rust_super_module;
use resolve_rust_roots::Walked;
use resolve_rust_cargo::rust_crate_dir_of;
use resolve_rust_context::rust_crate_graph_of;
use resolve_rust_context::rust_dependency_crates;
use resolve_rust_uses::RUST_STD_ROOTS;
use resolve_rust_context::RustCx;

/// The module a path's first segment names from `from` when no module of `from` is named so: a project crate, by the
/// name the file's crate's manifest gives it or by the crate's own; `Outside` for a dependency from outside the
/// project; `None` otherwise.
fn crate_named(first: &str, from: &RustModule, cx: RustCx) -> Option<Walked> {
    let graph = rust_crate_graph_of(cx);
    let own = rust_crate_dir_of(&from.file, &graph);
    let dep = own.as_ref().and_then(|own| {
        let c = graph.crates.get(own)?;
        if first == c.name { Some(own.clone()) } else { c.keys.get(first).cloned() }
    });
    match dep {
        Some(dep) => rust_lib_module(&dep, cx).map(Walked::Module),
        None => rust_dependency_crates(cx).contains(first).then_some(Walked::Outside),
    }
}

/// The module the segments of a `use` path walk to from `from`, the module the path is written in (the fork's
/// `rustWalkModules`): `crate::`, `self::` and `super::` as Rust reads them; a module `from` declares (2018 paths
/// start from the current module); a project crate by name. `Outside` for the standard library and every other
/// crate; `None` when a step finds no module the project holds. `depth` counts the re-export hops taken so far.
pub fn rust_walk_modules(segs: &[String], from: &RustModule, cx: RustCx, depth: usize) -> Option<Walked> {
    let Some((first, rest)) = segs.split_first() else {
        return Some(Walked::Module(from.clone()));
    };
    let mut at = match first.as_str() {
        "crate" => rust_crate_root_module(&from.file, cx),
        "self" => Some(from.clone()),
        "super" => rust_super_module(from, cx),
        f if RUST_STD_ROOTS.contains(&f) => return Some(Walked::Outside),
        f => match rust_submodule(from, f, cx, depth) {
            Some(m) => Some(m),
            None => match crate_named(f, from, cx)? {
                Walked::Outside => return Some(Walked::Outside),
                Walked::Module(m) => Some(m),
            },
        },
    };
    for seg in rest {
        let m = at?;
        at = match seg.as_str() {
            "self" => Some(m),
            "super" => rust_super_module(&m, cx),
            s => rust_submodule(&m, s, cx, depth),
        };
    }
    at.map(Walked::Module)
}
