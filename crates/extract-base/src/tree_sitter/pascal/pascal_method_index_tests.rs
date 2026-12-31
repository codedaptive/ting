// codechi:test zit
use super::pascal_probe_tests_support::with_pascal;
use crate::markup::markup_node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeMap;

/// The index over the given (kind, id, name, qualified name) nodes, sorted for comparison.
fn index_of(nodes: &[(NodeKind, &str, &str, &str)]) -> BTreeMap<String, String> {
    with_pascal("program P;\nbegin\nend.", |ctx, _| {
        for (kind, id, name, qualified) in nodes {
            let node = markup_node(id.to_string(), *kind, name, qualified.to_string(), "Test.pas", Language::Pascal, 0);
            ctx.result.nodes.push(node);
        }
        ctx.pascal_method_index().clone().into_iter().collect()
    })
}

fn entries(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

// tree-sitter.ts:9255-9276: names lowercased; a method's qualified name from every scope on, dotted.
#[test]
fn methods_are_indexed_by_name_and_every_qualified_suffix() {
    let index = index_of(&[(NodeKind::Method, "m", "Run", "Unit::TFoo::Run"), (NodeKind::Function, "f", "Helper", "Helper")]);
    assert_eq!(index, entries(&[("run", "m"), ("unit.tfoo.run", "m"), ("tfoo.run", "m"), ("helper", "f")]));
}

// The first node keeps a bare name; a later method takes a qualified key over it.
#[test]
fn the_first_node_keeps_a_bare_name_and_the_last_a_qualified_one() {
    let index = index_of(&[
        (NodeKind::Function, "f", "Run", "Run"),
        (NodeKind::Method, "a", "Run", "TA::Run"),
        (NodeKind::Method, "b", "Run", "Other::TA::Run"),
    ]);
    assert_eq!(index, entries(&[("run", "f"), ("ta.run", "b"), ("other.ta.run", "b")]));
}

// Only methods and functions are indexed; a function's qualified name adds nothing.
#[test]
fn other_kinds_and_function_scopes_are_not_indexed() {
    let index = index_of(&[(NodeKind::Class, "c", "TFoo", "TFoo"), (NodeKind::Function, "f", "Inner", "Outer::Inner")]);
    assert_eq!(index, entries(&[("inner", "f")]));
}

// The index is built once: a node made after its first use is not in it.
#[test]
fn the_index_is_built_at_its_first_use_only() {
    let keys = with_pascal("program P;\nbegin\nend.", |ctx, _| {
        ctx.pascal_method_index();
        ctx.result.nodes.push(markup_node("f".into(), NodeKind::Function, "Late", "Late".into(), "Test.pas", Language::Pascal, 0));
        ctx.pascal_method_index().len()
    });
    assert_eq!(keys, 0);
}
