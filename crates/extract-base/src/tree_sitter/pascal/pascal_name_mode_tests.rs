// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};

const SOURCE: &str = "program P;\nbegin\n  Before;\n  X := A;\n  OnClick := H;\n  if C then;\n  case D of 1: ; end;\n  \
                      for I := 1 to N do;\n  if E is TFoo then;\n  Run(@Obj.M, @G);\n  Foo[K] := 1;\n  Y := (Z);\n  \
                      FEvents.FOnGet := Q;\nend.";

// tree-sitter.ts:10057-10105, each identifier of SOURCE in order (`P` aside) with the mode its parent gives it.
#[test]
fn each_place_gives_the_forks_mode() {
    let expected: [(&str, Option<&str>); 22] = [
        ("Before", Some("call")),
        ("X", None),
        ("A", Some("read")),
        ("OnClick", None),
        ("H", Some("ref")),
        ("C", Some("read")),
        ("D", Some("read")),
        ("I", None),
        ("N", Some("read")),
        ("E", Some("read")),
        ("TFoo", None),
        ("Run", None),
        ("Obj", None),
        ("M", None),
        ("G", None),
        ("Foo", Some("recv")),
        ("K", Some("read")),
        ("Y", None),
        ("Z", Some("read")),
        ("FEvents", None),
        ("FOnGet", None),
        ("Q", Some("ref")),
    ];
    let found = with_pascal(SOURCE, |ctx, root| {
        (1..=expected.len())
            .map(|i| {
                let name = find(root, "identifier", i);
                let mode = name.parent().and_then(|parent| ctx.pascal_name_mode(name, parent));
                (ctx.walk_source().node_text(name).to_string(), mode)
            })
            .collect::<Vec<_>>()
    });
    let expected: Vec<(String, Option<&str>)> = expected.iter().map(|(name, mode)| (name.to_string(), *mode)).collect();
    assert_eq!(found, expected);
}

// tree-sitter.ts:10096-10097: `@Obj.Method` is a method pointer, a `ref`.
#[test]
fn an_address_of_a_dotted_name_is_a_ref() {
    let mode = with_pascal(SOURCE, |ctx, root| {
        let dot = find(root, "exprDot", 0);
        dot.parent().and_then(|parent| ctx.pascal_name_mode(dot, parent))
    });
    assert_eq!(mode, Some("ref"));
}
