// codechi:test rit
use super::pascal_fixture::{ids, pnode, project};
use super::{pascal_name_index, PascalMemo};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_pascal_name_index() {
    let ctx = project(
        &[("b.pas", ""), ("a.pas", ""), ("c.go", "")],
        vec![
            pnode("foo_b", NodeKind::Class, "tfoo", "tfoo", "b.pas", 1),
            pnode("foo_a", NodeKind::Class, "TFoo", "TFoo", "a.pas", 1),
            pnode("run", NodeKind::Method, "Run", "TFoo::Run", "a.pas", 3),
            node("go", NodeKind::Class, "TFoo", "TFoo", "c.go", Language::Go, 1),
        ],
    );
    let memo = PascalMemo::default();
    let index = pascal_name_index(&ctx, &memo);
    let mut keys: Vec<&String> = index.keys().collect();
    keys.sort();
    assert_eq!(keys, ["run", "tfoo"]);
    let rows = [("tfoo", vec!["foo_a", "foo_b"]), ("run", vec!["run"])];
    for (name, expected) in rows {
        assert_eq!(ids(&index[name]), expected, "{name}");
    }
}
