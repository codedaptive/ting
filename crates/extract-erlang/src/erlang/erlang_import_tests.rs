// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;

#[test]
fn include_paths_and_import_modules_each_create_one_node_and_one_reference() {
    let result = run("-module(m).\n-include(\"r.hrl\").\n-include_lib(\"kernel/r.hrl\").\n-import('lists', [map/2]).");
    let imports: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Import)
        .map(|n| n.name.as_str())
        .collect();
    assert_eq!(imports, ["r.hrl", "kernel/r.hrl", "lists"]);
    assert_eq!(references(&result, EdgeKind::Imports), imports);
    assert_eq!(
        named(&result, "r.hrl").signature.as_deref(),
        Some("-include(\"r.hrl\").")
    );
}
