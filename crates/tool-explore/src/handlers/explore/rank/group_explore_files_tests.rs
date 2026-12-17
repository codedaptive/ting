// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{gather, sym};
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_named_function_evidence_earns_fifty_weighted_points() {
    let n = sym("run", 1, 3);
    let fixture = TestProject::with_rows("group", &[n.clone()], &[], &[], false);
    let mut g = gather();
    g.subgraph.insert(n);
    g.named_ids.insert("run".into());
    let groups = group_explore_files(&fixture.open(), &g);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].meta.score, 50.0);
    assert_eq!(groups[0].path, "a.ts");
}
