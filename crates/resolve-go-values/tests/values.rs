use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_context_memory::graph;
use resolve_go_syntax::go_chain_links;
use resolve_go_types::GoTypeText;
use resolve_go_values::{
    go_method_on_element, go_package_value_type_of, go_receiver_chain_type, go_valued_has_no_project_methods,
};
use shared_model::{EdgeKind, Language::Go, NodeKind::*};

#[test]
fn elements_distinguish_unreadable_types_from_decided_misses() {
    let file = "lib.go";
    let ctx = graph(vec![node("box", Struct, "Box", "Box", file, Go, 2),
        node("run", Method, "Run", "Box::Run", file, Go, 3)],
        &[(file, "package app\ntype Box struct{}\nfunc (b Box) Run() {}")], &[]);
    let memo = Default::default();
    let r = uref("caller", "Run", EdgeKind::Calls.into(), file, Go, 4);
    let lookup = |t: &GoTypeText| go_method_on_element(t, &r, &ctx, &memo);
    let ty = |name: &str| GoTypeText { text: name.into(), file: file.into(), params: None };
    for name in ["Box", "*Box"] {
        assert!(!go_valued_has_no_project_methods(&ty(name), &ctx, &memo));
        assert_eq!(lookup(&ty(name)).flatten().unwrap().target_node_id, "run");
    }
    for name in ["**Box", "[]Box", "int"] {
        assert!(go_valued_has_no_project_methods(&ty(name), &ctx, &memo));
        assert_eq!(lookup(&ty(name)), Some(None));
    }
    assert_eq!(lookup(&ty("Unknown")), None);
    assert!(!go_valued_has_no_project_methods(&ty("Unknown"), &ctx, &memo));
    let parameter = |bound: &str| GoTypeText {
        params: Some(std::rc::Rc::new([("T".into(), bound.into())].into())), ..ty("T")
    };
    assert_eq!(lookup(&parameter("")), None);
    assert_eq!(lookup(&parameter("comparable")), Some(None));
    assert_eq!(lookup(&parameter("Box")).flatten().unwrap().target_node_id, "run");
}

#[test]
fn package_values_use_written_or_inferred_types() {
    let file = "lib.go";
    let ctx = graph(vec![], &[(file, "package app\nimport \"errors\"\nvar a *Box\nvar b = &Box{}\n\
        var c = errors.New(\"missing\")\nconst (\n D Role = iota\n E\n)\nconst F = 1")], &[]);
    let memo = Default::default();
    let read = |name, kind, line| go_package_value_type_of(&node(name, kind, name, name, file, Go, line), &ctx, &memo);
    assert_eq!(read("a", Variable, 3).unwrap().unwrap().written, "*Box");
    assert!(read("b", Variable, 4).unwrap().unwrap().written.ends_with("Box"));
    assert_eq!(read("c", Variable, 5), Some(None));
    assert_eq!(read("E", Constant, 8).unwrap().unwrap().written, "Role");
    assert_eq!(read("F", Constant, 10), None);
    assert_eq!(read("other", Variable, 3), None);
    assert_eq!(read("a", Variable, 0), None);
}

#[test]
fn chain_assertion_sets_only_the_first_result_within_the_depth_limit() {
    let ctx = graph(vec![], &[("lib.go", "package app")], &[]);
    let memo = Default::default();
    let (links, _) = go_chain_links("x.(Box)", 0, false);
    let lookup = |links, depth, result| go_receiver_chain_type(
        links, false, 0, "lib.go", None, &ctx, &memo, depth, result,
    );
    let limit = resolve_go_specs::GO_VALUE_DEPTH;
    assert_eq!(lookup(&links, limit, 0).unwrap().unwrap().text, "Box");
    assert_eq!(lookup(&links, limit + 1, 0), None);
    assert_eq!(lookup(&links, 0, 1), None);
    assert_eq!(lookup(&links[1..], 0, 0), None);
    assert_eq!(lookup(&[], 0, 0), None);
}
