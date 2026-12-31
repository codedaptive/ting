// codechi:test zit
use super::{
    build_explore_relationships::build_explore_relationships, explore_test_fixture::gather,
};
use crate::explore::diagnostics::get_explore_output_budget;
#[test]
fn a_small_project_has_no_relationship_overhead() {
    assert!(
        build_explore_relationships(&gather().subgraph, get_explore_output_budget(3)).is_empty()
    );
}
