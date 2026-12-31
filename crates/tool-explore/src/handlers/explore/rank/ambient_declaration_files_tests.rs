// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::sym;
use super::*;
use ::shared::NodeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_an_unreferenced_shape_only_file_is_ambient_but_an_implementation_is_not() {
    let mut shape = sym("Shape", 1, 3);
    shape.kind = NodeKind::Interface;
    let mut body = sym("run", 1, 3);
    body.file_path = "b.ts".into();
    let fixture = TestProject::with_rows("ambient", &[shape, body], &[], &[], false);
    assert_eq!(
        ambient_declaration_files(&fixture.open(), &["a.ts".into(), "b.ts".into()]),
        std::collections::HashSet::from(["a.ts".into()])
    );
}
