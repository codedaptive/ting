// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{pascal_routine_names, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_pascal_routine_names() {
    let ctx = project(
        &[("a.pas", "")],
        vec![
            pnode("run", NodeKind::Method, "Run", "TFoo::Run", "a.pas", 1),
            pnode("helper", NodeKind::Function, "Helper", "Helper", "a.pas", 2),
            pnode("value", NodeKind::Field, "FValue", "TFoo::FValue", "a.pas", 3),
            pnode("foo", NodeKind::Class, "TFoo", "TFoo", "a.pas", 4),
        ],
    );
    let memo = PascalMemo::default();
    let mut names: Vec<&String> = pascal_routine_names(&ctx, &memo).iter().collect();
    names.sort();
    assert_eq!(names, ["helper", "run"]);
}
