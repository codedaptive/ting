use extract_base::tree_sitter::extract_tree_sitter;
use shared_model::NodeKind;
use extract_probes::RustFunctions;

#[test]
fn same_name_functions_on_different_lines_get_different_ids() {
    let result = extract_tree_sitter("src/sample.rs", "fn f() {}\nfn f() {}\n", &RustFunctions);
    let ids: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Function && n.name == "f")
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
}
