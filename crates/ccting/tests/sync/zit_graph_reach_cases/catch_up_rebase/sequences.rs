use std::cell::OnceCell;
use std::fs;

use ::shared::{EdgeKind, Node};
use ::store::layer_file::{EdgeOverride, LayerFileReads, OverrideCause};
use ::store::{EdgeKey, ReferenceKey, Store};

use super::answers::{assert_calls, node, parked};
use super::run_case::{run_case, run_case_with_zone_setup};
use crate::support::write;

fn assert_parked(store: &Store, caller: &Node, name: &str) -> ReferenceKey {
    let references = parked(store, caller);
    assert_eq!(references.len(), 1, "{references:?}");
    let reference = &references[0];
    assert_eq!(reference.from_node_id, caller.id);
    assert_eq!(reference.reference_name, name);
    assert_eq!(reference.line, 1);
    ReferenceKey::from(reference)
}

#[test]
fn zit_deleted_below_caller_leaves_no_parked_override() {
    let original = OnceCell::new();
    run_case(
        "deleted-parked-caller",
        &[
            ("src/caller.ts", "export function caller() { foo(); }\n"),
            ("src/other.ts", "export function other() {}\n"),
        ],
        &[("src/a.ts", "export function foo() {}\n")],
        |root| fs::remove_file(root.join("src/caller.ts")).unwrap(),
        |root, layer| {
            let caller = node(root, "src/caller.ts", "caller", 1);
            assert_calls(root, &caller, &[]);
            let hidden = assert_parked(root, &caller, "foo");
            let overrides = layer.reference_overrides().unwrap();
            assert_eq!(overrides.len(), 1, "{overrides:?}");
            assert_eq!(overrides[0].hidden, hidden);
            assert!(!overrides[0].causes.is_empty());
            assert_eq!(node(layer, "src/caller.ts", "caller", 1).id, caller.id);
            assert_calls(layer, &caller, &[(&node(layer, "src/a.ts", "foo", 1), 1)]);
            assert!(parked(layer, &caller).is_empty());
            original.set(caller).unwrap();
        },
        |root, layer| {
            let caller = original.get().unwrap();
            for store in [root, layer] {
                assert!(store.file_by_path("src/caller.ts").unwrap().is_none());
                assert!(store.node_by_id(&caller.id).unwrap().is_none());
                assert_calls(store, caller, &[]);
                assert!(parked(store, caller).is_empty());
            }
            assert!(layer.reference_overrides().unwrap().is_empty());
            assert!(layer.edge_overrides().unwrap().is_empty());
            let foo = node(layer, "src/a.ts", "foo", 1);
            assert!(layer.edges_into(&[&foo.id], &[EdgeKind::Calls]).unwrap().is_empty());
        },
    );
}

#[test]
fn zit_parent_deletes_override_caller_and_target() {
    let original = OnceCell::new();
    run_case_with_zone_setup(
        "deleted-caller-and-target",
        &[
            ("src/a.ts", "export function foo() {}\n"),
            ("src/caller.ts", "export function caller() { foo(); }\n"),
            ("src/other.ts", "export function other() {}\n"),
        ],
        &[],
        Some(|zone| {
            fs::remove_file(zone.join("src/a.ts")).unwrap();
            write(zone, "src/b.ts", "export function foo() { return \"b\"; }\nexport function extra() {}\n");
        }),
        |root| {
            fs::remove_file(root.join("src/a.ts")).unwrap();
            fs::remove_file(root.join("src/caller.ts")).unwrap();
        },
        |root, layer| {
            let caller = node(root, "src/caller.ts", "caller", 1);
            let a = node(root, "src/a.ts", "foo", 1);
            let b = node(layer, "src/b.ts", "foo", 1);
            assert_ne!(a.id, b.id);
            assert_calls(root, &caller, &[(&a, 1)]);
            assert_eq!(layer.tombstones().unwrap(), ["src/a.ts"]);
            assert!(layer.file_by_path("src/a.ts").unwrap().is_none());
            assert_eq!(node(layer, "src/caller.ts", "caller", 1).id, caller.id);
            assert_calls(layer, &caller, &[(&b, 1)]);
            assert!(parked(layer, &caller).is_empty());
            let calls = root.edges_out_of(&[&caller.id], &[EdgeKind::Calls]).unwrap();
            assert_eq!(layer.edge_overrides().unwrap(), [EdgeOverride {
                hidden: EdgeKey::from(&calls[0]),
                causes: [OverrideCause::UnpairedNode(a.id.clone())].into(),
            }]);
            original.set((caller, a, b)).unwrap();
        },
        |root, layer| {
            let (caller, a, b) = original.get().unwrap();
            for store in [root, layer] {
                for removed in [caller, a] {
                    assert!(store.file_by_path(&removed.file_path).unwrap().is_none());
                    assert!(store.nodes_by_file(&removed.file_path).unwrap().is_empty());
                    assert!(store.node_by_id(&removed.id).unwrap().is_none());
                }
                assert_calls(store, caller, &[]);
                assert!(parked(store, caller).is_empty());
                assert!(store.edges_into(&[&a.id, &b.id], &[EdgeKind::Calls]).unwrap().is_empty());
            }
            assert!(layer.edge_overrides().unwrap().is_empty());
            assert!(layer.reference_overrides().unwrap().is_empty());
            assert!(layer.tombstones().unwrap().is_empty());
            assert!(root.file_by_path("src/b.ts").unwrap().is_none());
            assert!(layer.file_by_path("src/b.ts").unwrap().is_some());
            assert_eq!(node(layer, "src/b.ts", "foo", 1).id, b.id);
            node(layer, "src/b.ts", "extra", 2);
        },
    );
}

#[test]
fn zit_rebase_leaves_path_and_binds_parked_reference() {
    let caller = |root: &Store, layer: &Store| {
        assert_calls(root, &node(root, "src/caller.ts", "caller", 1), &[]);
        assert!(layer.held_paths().unwrap().iter().any(|held| held == "src/caller.ts"));
        node(layer, "src/caller.ts", "caller", 1)
    };
    run_case(
        "leaving-path",
        &[
            ("src/a.ts", "export function foo() {}\n"),
            ("src/b.ts", "export function other() {}\n"),
            ("src/caller.ts", "export function caller() {}\n"),
        ],
        &[
            ("src/a.ts", "\nexport function foo() {}\n"),
            ("src/caller.ts", "export function caller() { foo(); bar(); }\n"),
        ],
        |root| {
            write(root, "src/a.ts", "\nexport function foo() {}\n");
            write(root, "src/b.ts", "export function bar() {}\n");
        },
        |root, layer| {
            let caller = caller(root, layer);
            assert!(layer.held_paths().unwrap().iter().any(|held| held == "src/a.ts"));
            let foo = node(layer, "src/a.ts", "foo", 2);
            assert_ne!(foo.id, node(root, "src/a.ts", "foo", 1).id);
            assert_calls(layer, &caller, &[(&foo, 1)]);
            assert_parked(layer, &caller, "bar");
        },
        |root, layer| {
            let caller = caller(root, layer);
            assert!(!layer.held_paths().unwrap().iter().any(|held| held == "src/a.ts"));
            let foo = node(root, "src/a.ts", "foo", 2);
            let bar = node(root, "src/b.ts", "bar", 1);
            assert_eq!(node(layer, "src/a.ts", "foo", 2).id, foo.id);
            assert_eq!(node(layer, "src/b.ts", "bar", 1).id, bar.id);
            assert_calls(layer, &caller, &[(&foo, 1), (&bar, 1)]);
            assert!(parked(layer, &caller).is_empty());
        },
    );
}
