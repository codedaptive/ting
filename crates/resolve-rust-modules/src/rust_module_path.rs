//! `rust_module_path`: a Rust file's module path from its crate root, its crate's name and its declaring file.

use crate::rust_declaring_parent::rust_declaring_parent;
use resolve_rust_roots::rust_file_module;
use crate::rust_lib_module::rust_lib_module;
use resolve_rust_context::rust_path_claim;
use resolve_rust_context::rust_placed_by_name;
use resolve_rust_cargo::rust_crate_dir_of;
use resolve_rust_context::rust_crate_graph_of;
use resolve_rust_context::RustCx;
use resolve_rust_layout::ModulePath;

/// How many modules the walk climbs before it gives up: deeper than any real module tree, and it ends a `#[path]`
/// cycle.
const MAX_STEPS: usize = 64;

/// The name other crates write for the crate whose root is `root`: its crate's name (the `[lib]` name when set, else
/// the package name with `-` as `_`), when `root` is that package's library root; `None` for a binary's, an example's,
/// a test's or a bench's root, and outside every crate.
fn crate_name(root: &str, cx: RustCx) -> Option<String> {
    let graph = rust_crate_graph_of(cx);
    let dir = rust_crate_dir_of(root, &graph)?;
    let lib = rust_lib_module(&dir, cx)?;
    graph.crates.get(&dir).filter(|_| lib.file == root).map(|c| c.name.clone())
}

/// `file`'s module path (`crate::a::b`; a crate root's is `crate`), walked up through `rust_declaring_parent` to a
/// crate root; `parent` is the file of the first module above it. A file on disk that is no crate root, that the
/// regular rules do not place and that no single `#[path]` loads has no module path; a path not on disk answers as
/// the module it would be.
pub fn rust_module_path(file: &str, cx: RustCx) -> Option<ModulePath> {
    if cx.ctx.file_exists(file) && rust_path_claim(file, cx).is_none() && !rust_placed_by_name(file, cx) {
        return None;
    }
    let mut m = rust_file_module(file, cx);
    let mut segments = Vec::new();
    let mut parent = None;
    for _ in 0..MAX_STEPS {
        if m.root {
            let module_path = std::iter::once("crate".to_string()).chain(segments.into_iter().rev()).collect::<Vec<_>>();
            return Some(ModulePath { module_path: module_path.join("::"), crate_name: crate_name(&m.file, cx), parent });
        }
        let (name, up) = rust_declaring_parent(&m, cx)?;
        parent.get_or_insert_with(|| up.file.clone());
        segments.push(name);
        m = up;
    }
    None
}
