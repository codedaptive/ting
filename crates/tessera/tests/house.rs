//! Enforce Ting's dependency table on every declared workspace edge.
#[path = "house/graph.rs"]
mod graph;
#[path = "house/ledger.rs"]
mod ledger;
#[path = "house/policy.rs"]
mod policy;

use policy::permits;

#[test]
fn dependency_boundaries() {
    let found = graph::violations(&graph::metadata());
    let allowed = ledger::read();
    let new: Vec<_> = found.difference(&allowed).collect();
    let stale: Vec<_> = allowed.difference(&found).collect();
    assert!(new.is_empty() && stale.is_empty(), "forbidden {new:#?}\nremove stale allowances {stale:#?}");
    ledger::history(&allowed);
}

#[test]
fn kind_table() {
    let kinds = ["data", "pure", "interface", "logic", "implementation", "program"];
    for (from, mask) in kinds.into_iter().zip(["000000", "100000", "100000", "111000", "110000", "111111"]) {
        for (to, bit) in kinds.into_iter().zip(mask.bytes()) {
            assert_eq!(permits("a", from, "b", to, false, false), bit == b'1', "{from} -> {to}");
        }
    }
    assert!(permits("store-handle", "implementation", "graph-api", "interface", false, false));
    assert!(!permits("store-handle", "implementation", "source-api", "interface", false, false));
}

#[test]
fn test_dependencies() {
    for dev in [false, true] {
        assert_eq!(permits("a", "implementation", "vcs-contract", "logic", dev, false), dev);
        assert_eq!(permits("a", "logic", "graph-memory", "implementation", dev, false), dev);
        assert_eq!(permits("a", "pure", "graph-api", "interface", dev, true), dev);
        assert!(!permits("a", "logic", "store-handle", "implementation", dev, false));
    }
    assert!(!permits("a", "logic", "graph-api", "interface", false, true));
}

#[test]
fn exceptions_only_shrink() {
    let entries = |keys: &[&str]| keys.iter().map(|s| s.to_string()).collect();
    let old = entries(&["depth a 6", "logic a normal logic b"]);
    assert!(ledger::shrinks(&old, &entries(&["depth a 5"])));
    assert!(!ledger::shrinks(&old, &entries(&["depth a 7"])));
    assert!(!ledger::shrinks(&old, &entries(&["depth b 5"])));
    assert!(!ledger::shrinks(&old, &entries(&["logic a normal logic c"])));
}

#[test]
fn local_declarations() {
    use serde_json::json;
    let package = |name: &str, kind: &str, deps: &[serde_json::Value]| json!({
        "name": name, "manifest_path": format!("/root/{name}/Cargo.toml"),
        "metadata": {"ting": {"kind": kind}}, "dependencies": deps, "targets": [{"kind":["test"]}]
    });
    let link = |name: &str, mode: &str| json!({
        "path": format!("/root/{name}"), "kind": mode, "features": [],
        "rename": "other", "optional": true, "target": "cfg(windows)"
    });
    let found = graph::violations(&json!({"packages":[
        package("a", "logic", &[link("b", "build"), link("c", "dev")]),
        package("b", "implementation", &[link("c", "normal")]),
        package("c", "pure", &[link("d", "normal")]),
        package("d", "data", &[link("e", "normal")]),
        package("e", "data", &[link("a", "dev")]),
    ]}));
    let expected = [
        "logic a build implementation b", "data d normal data e",
        "data e dev logic a", "depth a 4", "depth e 5",
    ];
    assert_eq!(found, expected.into_iter().map(String::from).collect());
}
