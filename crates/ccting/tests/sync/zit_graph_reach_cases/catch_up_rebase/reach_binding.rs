use std::collections::BTreeSet;

use ::shared::{EdgeKind, Node};
use ::store::layer_file::{EdgeOverride, LayerFileReads, OverrideCause, ReferenceOverride};
use ::store::{EdgeKey, ReferenceKey, Store};

use super::answers::{assert_calls, node, parked};
use super::run_case::run_case;
use crate::support::write;

pub(super) const NOTHING: [(String, u32); 0] = [];

pub(super) fn waiting(store: &Store, caller: &Node) -> Vec<(String, u32)> {
    parked(store, caller).into_iter()
        .map(|reference| (reference.reference_name, reference.line))
        .collect()
}

pub(super) fn assert_reference_override(root: &Store, layer: &Store, caller: &Node, cause: OverrideCause) {
    let expected: Vec<_> = parked(root, caller).iter()
        .map(|reference| ReferenceOverride {
            hidden: ReferenceKey::from(reference),
            causes: BTreeSet::from([cause.clone()]),
        })
        .collect();
    assert_eq!(expected.len(), 1, "one parked reference below to hide");
    let actual: Vec<_> = layer.reference_overrides().unwrap().into_iter()
        .filter(|entry| entry.hidden.from_node_id == caller.id)
        .collect();
    assert_eq!(actual, expected);
}

fn assert_bound(store: &Store, caller: &Node, target: &Node) {
    assert_calls(store, caller, &[(target, 1)]);
    assert_eq!(waiting(store, caller), NOTHING);
}

fn assert_parked(store: &Store, caller: &Node) {
    assert_calls(store, caller, &[]);
    assert_eq!(waiting(store, caller), [("foo".to_string(), 1)]);
}

fn caller(store: &Store) -> Node {
    node(store, "src/caller.ts", "caller", 1)
}

fn foo(store: &Store, path: &str, line: u32) -> Node {
    node(store, path, "foo", line)
}

#[test]
fn zit_below_adds_caller_into_layer_definition() {
    run_case(
        "zit_below_adds_caller_into_layer_definition",
        &[("src/a.ts", "export function foo() {}\n"),
          ("src/caller.ts", "export function caller() {}\n")],
        &[("src/a.ts", "\nexport function foo() {}\n")],
        |root| write(root, "src/caller.ts", "export function caller() { foo(); }\n"),
        |root, layer| {
            foo(root, "src/a.ts", 1);
            foo(layer, "src/a.ts", 2);
            for store in [root, layer] {
                assert_calls(store, &caller(store), &[]);
                assert_eq!(waiting(store, &caller(store)), NOTHING);
            }
        },
        |root, layer| {
            assert_bound(root, &caller(root), &foo(root, "src/a.ts", 1));
            assert_bound(layer, &caller(layer), &foo(layer, "src/a.ts", 2));
        },
    );
}

#[test]
fn zit_free_function_becomes_method_with_layer_definition() {
    run_case(
        "zit_free_function_becomes_method_with_layer_definition",
        &[("src/a.ts", "export function foo() {}\n"),
          ("src/caller.ts", "export function caller() { foo(); }\n")],
        &[("src/b.ts", "export function foo() {}\n")],
        |root| write(root, "src/a.ts", "export class A { foo() {} }\n"),
        |root, layer| {
            foo(layer, "src/b.ts", 1);
            for store in [root, layer] {
                assert_bound(store, &caller(store), &foo(store, "src/a.ts", 1));
            }
        },
        |root, layer| {
            node(root, "src/a.ts", "A", 1);
            assert_parked(root, &caller(root));
            assert_bound(layer, &caller(layer), &foo(layer, "src/b.ts", 1));
        },
    );
}

fn assert_renamed_definition(root: &Store, layer: &Store) {
    assert_bound(root, &caller(root), &foo(root, "src/a.ts", 1));
    node(layer, "src/a.ts", "renamed", 1);
    assert_bound(layer, &caller(layer), &foo(layer, "src/b.ts", 1));
}

#[test]
fn zit_layer_renames_one_of_two_definitions() {
    run_case(
        "zit_layer_renames_one_of_two_definitions",
        &[("src/a.ts", "export function foo() {}\n"),
          ("src/b.ts", "export function foo() {}\n"),
          ("src/caller.ts", "export function caller() { foo(); }\n"),
          ("src/other.ts", "export function other() {}\n")],
        &[("src/a.ts", "export function renamed() {}\n")],
        |root| write(root, "src/other.ts", "export function other() {}\nexport function more() {}\n"),
        assert_renamed_definition,
        |root, layer| {
            node(root, "src/other.ts", "more", 2);
            node(layer, "src/other.ts", "more", 2);
            assert_renamed_definition(root, layer);
        },
    );
}

fn assert_shifted_target(root: &Store, layer: &Store, line: u32) {
    let below_caller = caller(root);
    let hidden_target = foo(root, "src/a.ts", 1);
    assert_bound(root, &below_caller, &hidden_target);
    assert_bound(layer, &caller(layer), &foo(layer, "src/b.ts", line));
    let edges = root.edges_out_of(&[below_caller.id.as_str()], &[EdgeKind::Calls]).unwrap();
    let expected: Vec<_> = edges.iter()
        .map(|edge| EdgeOverride {
            hidden: EdgeKey::from(edge),
            causes: BTreeSet::from([OverrideCause::UnpairedNode(hidden_target.id.clone())]),
        })
        .collect();
    let actual: Vec<_> = layer.edge_overrides().unwrap().into_iter()
        .filter(|entry| entry.hidden.source == below_caller.id)
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn zit_override_edge_target_shifts_below() {
    run_case(
        "zit_override_edge_target_shifts_below",
        &[("src/a.ts", "export function foo() {}\n"),
          ("src/b.ts", "export function foo() {}\n"),
          ("src/caller.ts", "export function caller() { foo(); }\n")],
        &[("src/a.ts", "export function replaced() {}\n")],
        |root| write(root, "src/b.ts", "\nexport function foo() {}\n"),
        |root, layer| assert_shifted_target(root, layer, 1),
        |root, layer| assert_shifted_target(root, layer, 2),
    );
}

fn assert_new_definition(root: &Store, layer: &Store) {
    assert_parked(root, &caller(root));
    assert_bound(layer, &caller(layer), &foo(layer, "src/a.ts", 1));
    assert_reference_override(root, layer, &caller(root), OverrideCause::Name("foo".into()));
}

#[test]
fn zit_parked_below_binds_to_new_layer_definition() {
    run_case(
        "zit_parked_below_binds_to_new_layer_definition",
        &[("src/caller.ts", "export function caller() { foo(); }\n"),
          ("src/other.ts", "export function other() {}\n")],
        &[("src/a.ts", "export function foo() {}\n")],
        |root| write(root, "src/other.ts", "export function other() {}\nexport function more() {}\n"),
        assert_new_definition,
        |root, layer| {
            node(root, "src/other.ts", "more", 2);
            node(layer, "src/other.ts", "more", 2);
            assert_new_definition(root, layer);
        },
    );
}
