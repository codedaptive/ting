use super::{
    cold_run_tests::context, scan_path_loads::scan_path_loads, shared_rust_project_tests::project,
};
#[test]
fn non_rust_files_contribute_no_loads() {
    assert!(
        scan_path_loads(&context(&[]), &["a.ts".into()], 2, &project())
            .unwrap()
            .is_empty()
    );
}
