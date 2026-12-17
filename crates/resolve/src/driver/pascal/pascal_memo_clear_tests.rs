// codechi:test rit
use super::pascal_fixture::{ids, pnode, project};
use super::{pascal_named, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_clear_forgets_the_name_index() {
    let before = project(&[("a.pas", "")], vec![pnode("foo", NodeKind::Function, "Foo", "Foo", "a.pas", 1)]);
    let after = project(&[("b.pas", "")], vec![pnode("bar", NodeKind::Function, "Bar", "Bar", "b.pas", 1)]);
    let mut memo = PascalMemo::default();
    assert_eq!(ids(pascal_named("foo", &before, &memo)), ["foo"]);
    memo.clear();
    let rows: [(&str, Vec<&str>); 2] = [("foo", vec![]), ("bar", vec!["bar"])];
    for (name, expected) in rows {
        assert_eq!(ids(pascal_named(name, &after, &memo)), expected, "{name}");
    }
}
