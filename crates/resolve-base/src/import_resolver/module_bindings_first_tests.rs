// codechi:test rit
//! Stable ordering of module bindings ahead of members in JS-family files.

use super::module_bindings_first::module_bindings_first;
use super::test_fixture::decl;
use ::shared::{Node, NodeKind};

fn nodes(path: &str) -> Vec<Node> {
    let mut member_one = decl(NodeKind::Method, "one", path, 1, false);
    member_one.qualified_name = "Box::one".into();
    let mut binding_one = decl(NodeKind::Function, "one", path, 2, false);
    binding_one.qualified_name = "one".into();
    let mut member_two = decl(NodeKind::Method, "two", path, 3, false);
    member_two.qualified_name = "Box::two".into();
    let mut binding_two = decl(NodeKind::Function, "two", path, 4, false);
    binding_two.qualified_name = "two".into();
    vec![member_one, binding_one, member_two, binding_two]
}

#[test]
fn zut_parity_non_js_file_keeps_input_order() {
    let ids: Vec<_> = module_bindings_first("lib.py", nodes("lib.py"))
        .into_iter().map(|n| n.id).collect();
    assert_eq!(ids, ["one@lib.py:1", "one@lib.py:2", "two@lib.py:3", "two@lib.py:4"]);
}

#[test]
fn zut_parity_js_family_moves_bindings_first_stably() {
    for (path, expected) in [
        ("lib.js", ["one@lib.js:2", "two@lib.js:4", "one@lib.js:1", "two@lib.js:3"]),
        ("lib.mjs", ["one@lib.mjs:2", "two@lib.mjs:4", "one@lib.mjs:1", "two@lib.mjs:3"]),
        ("lib.tsx", ["one@lib.tsx:2", "two@lib.tsx:4", "one@lib.tsx:1", "two@lib.tsx:3"]),
    ] {
        let ids: Vec<_> = module_bindings_first(path, nodes(path))
            .into_iter().map(|n| n.id).collect();
        assert_eq!(ids, expected);
    }
}
