//! `is_rust_target_root`: is a Rust file a Cargo target's root?

use std::sync::OnceLock;

use regex::Regex;

use resolve_rust_cargo::rust_crate_dir_of;
use crate::rust_crate_graph_of::rust_crate_graph_of;
use crate::rust_cx::RustCx;

fn target_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:src/(?:lib|main)\.rs|src/bin/[^/]+(?:\.rs|/main\.rs)|(?:tests|examples|benches)/[^/]+(?:\.rs|/main\.rs)|build\.rs)$")
            .expect("literal regex")
    })
}

/// Whether `file_path` is a Cargo target's root (fork 4fdda779 `isRustTargetRoot`): its crate's `src/lib.rs`,
/// `src/main.rs`, `src/bin/x.rs`, `tests/x.rs`, `examples/x.rs`, `benches/x.rs` (or their `x/main.rs`), `build.rs`, or
/// a lib, bin, example, test or bench root its manifest places with a `path`. In no crate the manifests name,
/// a `lib.rs` or `main.rs` anywhere.
pub fn is_rust_target_root(file_path: &str, cx: RustCx) -> bool {
    let graph = rust_crate_graph_of(cx);
    let Some(dir) = rust_crate_dir_of(file_path, &graph) else {
        let base = file_path.rsplit('/').next().unwrap_or(file_path);
        return base == "lib.rs" || base == "main.rs";
    };
    if let Some(c) = graph.crates.get(&dir) {
        if c.lib.as_deref() == Some(file_path)
            || c.bins.iter().any(|b| b == file_path)
            || c.others.iter().any(|o| o == file_path)
        {
            return true;
        }
    }
    let rel = if dir.is_empty() { file_path } else { file_path.get(dir.len() + 1..).unwrap_or_default() };
    target_re().is_match(rel)
}
