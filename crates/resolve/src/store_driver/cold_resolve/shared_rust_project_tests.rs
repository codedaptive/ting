use super::{cold_run_tests::context, SharedRustProject};
pub(super) fn project() -> SharedRustProject {
    SharedRustProject {
        crate_map: Default::default(),
        graph: Default::default(),
        project_crates: std::sync::Arc::new([String::from("local")].into()),
        dependency_crates: Default::default(),
        files_by_dir: Default::default(),
        path_loads: Default::default(),
    }
}
#[test]
fn no_rust_files_skip_the_project_scan() {
    assert!(SharedRustProject::build(&context(&[]), 4)
        .unwrap()
        .is_none());
}
