use super::{extract_tree_sitter, Ts};
use shared_model::{EdgeKind, ReferenceKind};
use extract_probes::{Consume, HandleOuter};

#[test]
fn consumed_subtrees_capture_forward_callbacks_and_skip_initializers_the_hook_already_walked() {
    for walk in [false, true] {
        let result = extract_tree_sitter(
            "test.ts",
            "const cfg = register(callback); function callback() {}",
            &Ts(Box::new(Consume { walk })),
        );
        let refs: Vec<_> = result
            .unresolved_references
            .iter()
            .filter(|r| r.reference_kind == ReferenceKind::FunctionRef)
            .collect();
        assert_eq!(refs.len(), 1);
        let owner = if walk {
            result.nodes.iter().find(|n| n.name == "cfg").unwrap()
        } else {
            &result.nodes[0]
        };
        assert_eq!(refs[0].from_node_id, owner.id);
        assert_eq!(refs[0].reference_name, "callback");
    }
}

#[test]
fn a_handled_call_still_visits_the_arguments() {
    let result = extract_tree_sitter("test.ts", "function run() { outer(inner()); }", &Ts(Box::new(HandleOuter)));
    let calls: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(calls, ["inner"]);
}

#[test]
fn a_hook_can_select_one_declaration_for_default_dispatch() {
    let result = extract_tree_sitter(
        "example.ts",
        "function one() { inner(); } function two() { skipped(); }",
        &Ts(Box::new(extract_probes::FirstDeclaration)),
    );
    let [file, one] = result.nodes.as_slice() else { panic!("{:?}", result.nodes) };
    assert_eq!((file.name.as_str(), one.name.as_str()), ("example.ts", "one"));
    let calls: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str()))
        .collect();
    assert_eq!(calls, [(one.id.as_str(), "inner")]);
}
