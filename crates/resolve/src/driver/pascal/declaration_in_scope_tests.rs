// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{declaration_in_scope, PascalMemo};
use ::resolve_base::types::ResolvedBy;
use ::shared::{Node, NodeKind};

const MAIN: &str = "unit Main;
uses UnitA, UnitB;
type
  TFoo = class
  end;
";

#[test]
fn zut_declaration_in_scope() {
    let foo = pnode("foo", NodeKind::Class, "TFoo", "TFoo", "src/main.pas", 4);
    let ctx = project(
        &[("src/main.pas", MAIN), ("src/unit_a.pas", ""), ("src/unit_b.pas", "")],
        vec![
            pnode("main", NodeKind::Module, "Main", "Main", "src/main.pas", 1),
            Node { start_column: 5, ..pnode("use_a", NodeKind::Import, "UnitA", "UnitA", "src/main.pas", 2) },
            Node { start_column: 12, ..pnode("use_b", NodeKind::Import, "UnitB", "UnitB", "src/main.pas", 2) },
            foo.clone(),
            pnode("run", NodeKind::Method, "Run", "TFoo::Run", "src/main.pas", 6),
            pnode("nested_helper", NodeKind::Function, "Helper", "TFoo::Run::Helper", "src/main.pas", 7),
            pnode("helper", NodeKind::Function, "Helper", "Helper", "src/main.pas", 20),
            pnode("unit_a", NodeKind::Module, "UnitA", "UnitA", "src/unit_a.pas", 1),
            pnode("shared_a", NodeKind::Variable, "Shared", "Shared", "src/unit_a.pas", 3),
            pnode("only_a", NodeKind::Constant, "OnlyA", "OnlyA", "src/unit_a.pas", 4),
            pnode("unit_b", NodeKind::Module, "UnitB", "UnitB", "src/unit_b.pas", 1),
            pnode("shared_b", NodeKind::Variable, "Shared", "Shared", "src/unit_b.pas", 3),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        (Some(&foo), "caller", "run", Some(("run", ResolvedBy::InstanceMethod, 0.9))),
        (Some(&foo), "caller", "helper", Some(("helper", ResolvedBy::ExactMatch, 0.9))),
        (Some(&foo), "run", "helper", Some(("nested_helper", ResolvedBy::ExactMatch, 0.95))),
        (Some(&foo), "caller", "shared", Some(("shared_b", ResolvedBy::Import, 0.85))),
        (None, "caller", "onlya", Some(("only_a", ResolvedBy::Import, 0.85))),
        (None, "caller", "run", None),
        (Some(&foo), "caller", "absent", None),
    ];
    for (cls, from, lower, expected) in rows {
        let found = declaration_in_scope(lower, cls, &pref(from, "src/main.pas", 12), &ctx, &memo);
        let found = found.map(|f| (f.node.id, f.resolved_by, f.confidence));
        assert_eq!(found, expected.map(|(id, by, c)| (id.to_string(), by, c)), "{from} {lower}");
    }
}
