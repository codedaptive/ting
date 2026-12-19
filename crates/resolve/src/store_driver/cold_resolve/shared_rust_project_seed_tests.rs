use super::shared_rust_project_tests::project;
use crate::rust::RustMemo;
#[test]
fn shares_project_maps_and_only_seeds_loads_after_scan() {
    let project = project();
    for (include, expected) in [(false, false), (true, true)] {
        let memo = RustMemo::default();
        project.seed(&memo, include);
        assert!(std::sync::Arc::ptr_eq(
            &memo.graph.get("").unwrap(),
            &project.graph
        ));
        assert_eq!(memo.path_loads.get("").is_some(), expected);
    }
}
