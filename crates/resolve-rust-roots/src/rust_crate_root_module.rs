//! `rust_crate_root_module`: the root of the crate a file is in, what its `crate::` names.

use std::sync::OnceLock;

use regex::Regex;

use crate::rust_module::RustModule;
use crate::rust_nearest_root_module::rust_nearest_root_module;
use resolve_rust_layout::rust_parent_dir;
use resolve_rust_context::rust_path_claim;
use resolve_rust_cargo::rust_crate_dir_of;
use resolve_rust_context::rust_crate_graph_of;
use resolve_rust_context::RustCx;

fn target_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(src/bin|tests|examples|benches)/([^/]+?)(\.rs$|/)").expect("literal regex"))
}

fn root(file: &str) -> RustModule {
    RustModule { file: file.to_string(), dir: rust_parent_dir(file).to_string(), block: None, root: true, alt: None }
}

/// The root of the crate `file_path` is in (fork 4fdda779 `rustCrateRootModule`): an explicitly placed example, test
/// or bench is its own root without checking file existence; otherwise a conventional target's file if it exists;
/// for a file outside `src/`, the nearest existing lib or bin root its manifest places there (ripgrep's `[[bin]] path =
/// "crates/core/main.rs"`); else `src/main.rs` for that file or when there is no `src/lib.rs`, and `src/lib.rs`
/// otherwise, with the other root as `alt` when both exist; in no crate the manifests name, the nearest `lib.rs` or
/// `main.rs` above it. `None` when no single root is the file's: a `tests/support/` module serves every test that
/// declares it. A file one `#[path]` loads is in the crate of the file that declares it (name-matcher.ts:10331-10341).
pub fn rust_crate_root_module(file_path: &str, cx: RustCx) -> Option<RustModule> {
    claimed_root(file_path, cx, 0)
}

/// How many `#[path]` claims the walk to a crate root follows, as the fork does.
const MAX_CLAIMS: usize = 8;

/// The crate root of the file that claims `file_path`, `depth` claims into the walk; its own when none does.
fn claimed_root(file_path: &str, cx: RustCx, depth: usize) -> Option<RustModule> {
    match rust_path_claim(file_path, cx).filter(|_| depth < MAX_CLAIMS) {
        Some(claim) => claimed_root(&claim.file, cx, depth + 1),
        None => own_root(file_path, cx),
    }
}

/// The crate root the manifests and the file layout give `file_path`.
fn own_root(file_path: &str, cx: RustCx) -> Option<RustModule> {
    let graph = rust_crate_graph_of(cx);
    let Some(dir) = rust_crate_dir_of(file_path, &graph) else {
        return rust_nearest_root_module(file_path, cx);
    };
    if graph.crates.get(&dir).is_some_and(|c| c.others.iter().any(|o| o == file_path)) {
        return Some(root(file_path));
    }
    let base = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let rel = &file_path[base.len().min(file_path.len())..];
    if let Some(t) = target_re().captures(rel) {
        let file = if &t[3] == ".rs" { file_path.to_string() } else { format!("{base}{}/{}/main.rs", &t[1], &t[2]) };
        return cx.ctx.file_exists(&file).then(|| root(&file));
    }
    if !rel.starts_with("src/") {
        let krate = graph.crates.get(&dir);
        let holds = |r: &&String| {
            let parent = rust_parent_dir(r);
            (parent.is_empty() || file_path.starts_with(&format!("{parent}/"))) && cx.ctx.file_exists(r)
        };
        let mut own: Vec<&String> = krate.into_iter().flat_map(|c| c.lib.iter().chain(c.bins.iter())).filter(holds).collect();
        own.sort_by_key(|r| std::cmp::Reverse(r.len()));
        return own.first().map(|r| root(r));
    }
    let lib = format!("{base}src/lib.rs");
    let main = format!("{base}src/main.rs");
    let (has_lib, has_main) = (cx.ctx.file_exists(&lib), cx.ctx.file_exists(&main));
    if !has_lib && !has_main {
        return None;
    }
    let file = if has_main && (file_path == main || !has_lib) { main.clone() } else { lib.clone() };
    let alt = (has_lib && has_main).then(|| if file == lib { main } else { lib });
    Some(RustModule { file, dir: format!("{base}src"), block: None, root: true, alt })
}
