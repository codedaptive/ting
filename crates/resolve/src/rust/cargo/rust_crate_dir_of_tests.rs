// codechi:test zit
use super::rust_crate::RustCrate;
use super::rust_crate_dir_of::rust_crate_dir_of;
use super::rust_crate_graph::RustCrateGraph;

fn graph(dirs: &[&str]) -> RustCrateGraph {
    let mut g = RustCrateGraph::default();
    for d in dirs {
        g.crates.insert(d.to_string(), RustCrate::default());
    }
    g
}

#[test]
fn the_deepest_crate_holding_the_file_else_the_root_package() {
    let g = graph(&["", "crates/a", "crates/a/sub"]);
    assert_eq!(rust_crate_dir_of("crates/a/sub/src/lib.rs", &g).as_deref(), Some("crates/a/sub"));
    assert_eq!(rust_crate_dir_of("crates/a/src/lib.rs", &g).as_deref(), Some("crates/a"));
    assert_eq!(rust_crate_dir_of("crates/ab/src/lib.rs", &g).as_deref(), Some(""));
    assert_eq!(rust_crate_dir_of("src/x.rs", &graph(&["crates/a"])), None);
}
