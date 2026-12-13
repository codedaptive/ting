use resolve_rust_cargo::rust_crate_dir_of;
use resolve_scope_data::RustCrateGraph;

#[test]
fn nearest_complete_directory_wins() {
    let mut graph = RustCrateGraph::default();
    assert_eq!(rust_crate_dir_of("src/lib.rs", &graph), None);
    for path in ["", "pkg", "pkg/api"] {
        graph.crates.insert(path.into(), Default::default());
    }
    for (file, dir) in [("pkg/api/lib.rs", "pkg/api"), ("pkg/api2/lib.rs", "pkg"), ("pkg2/lib.rs", "")] {
        assert_eq!(rust_crate_dir_of(file, &graph).as_deref(), Some(dir));
    }
}
