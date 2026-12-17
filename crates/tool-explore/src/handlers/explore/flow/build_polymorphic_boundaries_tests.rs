// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_a_real_eight_implementation_method_family_announces_runtime_dispatch() {
    let mut base = sym("Shape", 1, 2);
    base.kind = NodeKind::Interface;
    let mut rows = vec![base];
    let mut edges = vec![];
    let mut family = vec![];
    for i in 0..8 {
        let owner_name = format!("Type{i}");
        let mut owner = sym(&owner_name, 1, 10);
        owner.kind = NodeKind::Class;
        owner.file_path = format!("t{i}.ts");
        let mut method = sym(&format!("run{i}"), 2, 3);
        method.name = "run".into();
        method.kind = NodeKind::Method;
        method.file_path = owner.file_path.clone();
        edges.push(edge(&owner.id, "Shape", EdgeKind::Implements));
        edges.push(edge(&owner.id, &method.id, EdgeKind::Contains));
        rows.push(owner);
        rows.push(method.clone());
        family.push(method);
    }
    let fixture = TestProject::with_rows("polymorphic", &rows, &edges, &[], false);
    let flow = ExploreFlow {
        families: vec![("run".into(), family)],
        ..Default::default()
    };
    let text = build_polymorphic_boundaries(&fixture.open(), &flow);
    assert!(text.contains("**8** types implementing `Shape`"));
    assert!(text.contains("runtime dispatch"));
}
