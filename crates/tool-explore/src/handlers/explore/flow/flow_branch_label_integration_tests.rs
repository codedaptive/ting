// codechi:test zit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::flow_branch_label;
use ::shared::{EdgeKind, Language};
use ::tool_support::project::test_project::{file_record, TestProject};

#[test]
fn flow_branch_label_returns_an_empty_label_for_a_caller_left_out_by_flat_sparse_checkout() {
    let path = "outside/a.ts";
    let mut caller = sym("alpha", 1, 5);
    caller.file_path = path.into();
    let fixture = TestProject::with_rows(
        "branch-flat-sparse",
        std::slice::from_ref(&caller),
        &[],
        &[file_record(path, Language::Typescript, 1)],
        false,
    );
    fixture.sparse_checkout(
        &[
            ("inside/b.ts", "export function run() {}"),
            (path, "function alpha() {\n if (ready) {\n  run();\n }\n}"),
        ],
        "inside",
    );
    assert!(!fixture.root().join(path).exists());
    let mut call = edge("alpha", "run", EdgeKind::Calls);
    call.line = Some(3);
    call.column = Some(2);
    assert_eq!(
        flow_branch_label(&fixture.open(), &caller, &call),
        Ok(String::new())
    );
}
