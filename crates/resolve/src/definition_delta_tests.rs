// codechi:test zut
use crate::{definition_delta, DefinitionChange};
use super::pair_nodes_tests::item;
use ::shared::NodeKind;
use std::collections::BTreeSet;

#[test]
fn zut_definition_delta() {
    let before_f = item("old-f", "f", "f", None, 1);
    let after_f = item("new-f", "f", "f", None, 9);
    let mut method_f = after_f.clone();
    method_f.kind = NodeKind::Method;
    let overload = |id, signature, line| {
        let mut n = item(id, "f", "C::f", Some(signature), line);
        n.kind = NodeKind::Method;
        n
    };
    let overloads = vec![overload("o1", "f(int)", 1), overload("o2", "f(str)", 2)];
    let added_overload = vec![overload("n1", "f(int)", 1), overload("n2", "f(str)", 2), overload("n3", "f(bool)", 3)];
    let rows = [
        ("body-only line shift", vec![before_f.clone()], vec![after_f.clone()], vec![]),
        ("name added", vec![before_f.clone()], vec![after_f.clone(), item("new-g", "g", "g", None, 3)], vec!["g"]),
        ("name removed", vec![before_f.clone(), item("old-g", "g", "g", None, 3)], vec![after_f.clone()], vec!["g"]),
        ("function became method", vec![before_f], vec![method_f], vec!["f"]),
        ("overload added", overloads.clone(), added_overload.clone(), vec!["f"]),
        ("overload removed", added_overload, overloads, vec!["f"]),
    ];
    let mut failures = Vec::new();
    for (name, before, after, expected) in rows {
        let got = definition_delta(&[DefinitionChange { path: "f.rs".into(), before, after, before_text: None }]);
        let expected: BTreeSet<String> = expected.into_iter().map(str::to_owned).collect();
        if got != expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
