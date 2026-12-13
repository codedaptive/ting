//! `rust_lib_module`: the root of a project crate's library.

use resolve_rust_roots::RustModule;
use resolve_rust_layout::rust_parent_dir;
use resolve_rust_context::rust_crate_graph_of;
use resolve_rust_context::RustCx;

/// The root of the library of the project crate at `crate_dir` (the fork's `rustLibModule`): what a path that starts
/// with the crate's name (`tokio::sync::…`) walks from. Its manifest's `[lib] path`, else `src/lib.rs`; `None` when the
/// file is not there.
pub(crate) fn rust_lib_module(crate_dir: &str, cx: RustCx) -> Option<RustModule> {
    let graph = rust_crate_graph_of(cx);
    let file = graph.crates.get(crate_dir).and_then(|c| c.lib.clone()).unwrap_or_else(|| {
        if crate_dir.is_empty() { "src/lib.rs".to_string() } else { format!("{crate_dir}/src/lib.rs") }
    });
    cx.ctx.file_exists(&file).then(|| RustModule {
        dir: rust_parent_dir(&file).to_string(),
        file,
        block: None,
        root: true,
        alt: None,
    })
}
