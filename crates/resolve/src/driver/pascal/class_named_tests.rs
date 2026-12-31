// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{class_named, PascalMemo};
use ::resolve_base::context::MemoryContext;
use ::shared::{Node, NodeKind};

const UNIT_B: &str = "unit UnitB;
type
  PFoo = ^TFoo; // a pointer
  TFooClass = class of TFoo;
  TFoo = class
  TBarAlias = TBar;
";

fn scope() -> MemoryContext {
    let forward = pnode("foo_a_forward", NodeKind::Class, "TFoo", "TFoo", "a/unit_a.pas", 3);
    project(
        &[
            ("a/unit_a.pas", ""),
            ("b/unit_b.pas", UNIT_B),
            ("c/main.pas", ""),
            ("d/only.pas", ""),
            ("e/two.pas", ""),
        ],
        vec![
            pnode("unit_a", NodeKind::Module, "UnitA", "UnitA", "a/unit_a.pas", 1),
            Node { end_line: 3, ..forward },
            pnode("foo_a", NodeKind::Class, "TFoo", "TFoo", "a/unit_a.pas", 5),
            pnode("unit_b", NodeKind::Module, "UnitB", "UnitB", "b/unit_b.pas", 1),
            pnode("pfoo", NodeKind::TypeAlias, "PFoo", "PFoo", "b/unit_b.pas", 3),
            pnode("foo_class", NodeKind::TypeAlias, "TFooClass", "TFooClass", "b/unit_b.pas", 4),
            pnode("foo_b", NodeKind::Class, "TFoo", "TFoo", "b/unit_b.pas", 5),
            pnode("bar_alias", NodeKind::TypeAlias, "TBarAlias", "TBarAlias", "b/unit_b.pas", 6),
            pnode("use_a", NodeKind::Import, "UnitA", "UnitA", "c/main.pas", 2),
            pnode("use_b", NodeKind::Import, "UnitB", "UnitB", "c/main.pas", 3),
            pnode("only", NodeKind::Class, "TOnly", "TOnly", "d/only.pas", 1),
            pnode("twice_d", NodeKind::Class, "TTwice", "TTwice", "d/only.pas", 2),
            pnode("twice_e", NodeKind::Class, "TTwice", "TTwice", "e/two.pas", 1),
        ],
    )
}

#[test]
fn zut_class_named() {
    let ctx = scope();
    let memo = PascalMemo::default();
    let rows = [
        ("TFoo", "a/unit_a.pas", Some("foo_a")),
        ("UnitA.TFoo", "a/unit_a.pas", Some("foo_a")),
        ("TFoo", "c/main.pas", Some("foo_b")),
        ("PFoo", "b/unit_b.pas", Some("foo_b")),
        ("TFooClass", "c/main.pas", Some("foo_b")),
        ("TBarAlias", "b/unit_b.pas", None),
        ("TOnly", "c/main.pas", Some("only")),
        ("TTwice", "c/main.pas", None),
        ("TMissing", "c/main.pas", None),
    ];
    for (type_name, from, expected) in rows {
        let found = class_named(type_name, from, 0, &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{type_name} from {from}");
    }
}
