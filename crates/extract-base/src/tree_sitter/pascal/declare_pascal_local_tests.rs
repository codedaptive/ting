// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use std::collections::HashMap;

const ROUTINE: &str = "program P;\nprocedure Run(const N: Integer; var S; A, B: TBar);\nvar\n  X, Y: TFoo;\nbegin\nend;\nbegin\nend.";

fn declared(kind: &str, nth: usize) -> HashMap<String, Option<String>> {
    with_pascal(ROUTINE, |ctx, root| {
        let mut names = HashMap::new();
        ctx.declare_pascal_local(&mut names, find(root, kind, nth));
        names
    })
}

fn names(entries: &[(&str, Option<&str>)]) -> HashMap<String, Option<String>> {
    entries.iter().map(|(n, t)| (n.to_string(), t.map(str::to_string))).collect()
}

// tree-sitter.ts:9394-9400: every identifier the declaration names, lowercased, with its type.
#[test]
fn every_name_of_a_declaration_takes_its_type_lowercased() {
    assert_eq!(declared("declVar", 0), names(&[("x", Some("TFoo")), ("y", Some("TFoo"))]));
    assert_eq!(declared("declArg", 2), names(&[("a", Some("TBar")), ("b", Some("TBar"))]));
    assert_eq!(declared("declArg", 0), names(&[("n", Some("Integer"))]));
}

#[test]
fn an_untyped_parameter_has_no_type() {
    assert_eq!(declared("declArg", 1), names(&[("s", None)]));
}

#[test]
fn a_name_already_declared_takes_the_new_declarations_type() {
    let names = with_pascal(ROUTINE, |ctx, root| {
        let mut names = HashMap::from([("x".to_string(), None), ("z".to_string(), Some("TZ".to_string()))]);
        ctx.declare_pascal_local(&mut names, find(root, "declVar", 0));
        names
    });
    assert_eq!(names["x"].as_deref(), Some("TFoo"));
    assert_eq!(names["z"].as_deref(), Some("TZ"));
}
