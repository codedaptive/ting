// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use ::shared::NodeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn wanted_spans_ignore_file_bookkeeping_and_keep_named_importance() {
    let fixture = TestProject::with_rows("wanted", &[], &[], &[], false);
    let project = fixture.open();
    let mut g = gather();
    let flow = ExploreFlow::default();
    let mut file = sym("file", 1, 2);
    file.kind = NodeKind::File;
    g.named_ids.insert("alpha".into());
    let wanted = wanted_from_nodes(
        &context(&project, &g, &flow),
        &group(vec![file, sym("alpha", 1, 2)]),
    );
    assert_eq!(wanted.len(), 1);
    assert_eq!(wanted[0].importance, 10.0);
    assert_eq!(wanted[0].name, "alpha");
}
