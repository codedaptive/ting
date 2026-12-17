#[test]
fn declarations_and_fields_select_methods_in_their_package() {
    use resolve_base_model::test_support::uref;
    use shared_model::fixtures::node;
    use resolve_base_model::types::ResolvedBy;
    use resolve_context_memory::graph;
    use resolve_go_values::{go_field_chain_call, infer_go_local_receiver};
    use shared_model::{Language::Go, NodeKind::*, ReferenceKind};

    let file = "main.go";
    let text = "package main\ntype Box struct {\n item *Item\n count int\n}\ntype Item struct{}\n\
        func (i *Item) Run() {}\nfunc f(box *Box, x *Item) {\n _ = box.item.Run\n}";
    let mut nodes = Vec::new();
    for (id, kind, name, qualified, start, end) in [
        ("box", Struct, "Box", "Box", 2, 5), ("item", Struct, "Item", "Item", 6, 6),
        ("method", Method, "Run", "Item::Run", 7, 7), ("f", Function, "f", "f", 8, 10),
    ] {
        let mut n = node(id, kind, name, qualified, file, Go, start);
        n.end_line = end;
        nodes.push(n);
    }
    let ctx = graph(nodes, &[(file, text)], &[]);
    let memo = Default::default();
    let mut r = uref("f", "box.item.Run", ReferenceKind::FunctionRef, file, Go, 9);
    r.column = 5;
    assert_eq!(infer_go_local_receiver("box", &r, &ctx, &memo).0.as_deref(), Some("Box"));
    assert_eq!(infer_go_local_receiver("unknown", &r, &ctx, &memo).0, None);
    let field = |receiver| go_field_chain_call(receiver, "Run", &r, &ctx, &memo);
    let found = field("box.item").unwrap();
    assert_eq!((found.target_node_id.as_str(), found.confidence, found.resolved_by),
        ("method", 0.85, ResolvedBy::InstanceMethod));
    for receiver in ["box", ".item", "box.", "box.item.next", "unknown.item", "box.count", "box.absent"] {
        assert_eq!(field(receiver), None, "{receiver}");
    }
}

#[test]
fn local_declarations_distinguish_asserted_literal_and_inferred_types() {
    use resolve_base_model::test_support::uref;
    use shared_model::fixtures::node;
    use resolve_context_memory::graph;
    use resolve_go_values::{go_asserted_local_type, infer_go_local_receiver};
    use shared_model::{Language::Go, NodeKind::*, ReferenceKind};

    let file = "example.go";
    let text = "package main\nimport \"net/http\"\ntype Box struct{}\nfunc (b Box) Run() {}\n\
        func makeBox() Box { return Box{} }\nfunc f(x any, outside http.Flusher, literal []Box) {\n\
        value := makeBox()\nlocal := x.(Box)\nremote := x.(http.Flusher)\n_ = local.Run\n}";
    let mut make = node("make", Function, "makeBox", "makeBox", file, Go, 5);
    make.signature = Some("() Box".into());
    make.end_line = 5;
    let ctx = graph(vec![
        node("type", Struct, "Box", "Box", file, Go, 3),
        node("method", Method, "Run", "Box::Run", file, Go, 4),
        node("f", Function, "f", "f", file, Go, 6),
        make,
    ], &[(file, text)], &[]);
    let memo = Default::default();
    let mut r = uref("f", "local.Run", ReferenceKind::FunctionRef, file, Go, 10);
    r.column = 4;
    let decl = |name| infer_go_local_receiver(name, &r, &ctx, &memo).1;
    assert_eq!(decl("local").asserted.unwrap().unwrap().name, "Box");
    assert_eq!(decl("remote").asserted, Some(None));
    assert_eq!(decl("literal").declared, Some(None));
    assert_eq!(decl("value").valued.unwrap().unwrap().text, "Box");
    assert_eq!(go_asserted_local_type("local", &r, &ctx, &memo).as_deref(), Some("Box"));
    assert_eq!(go_asserted_local_type("outside", &r, &ctx, &memo), None);
    let index = memo.scopes.index(&ctx, file).unwrap();
    let parameter = resolve_go_qualifiers::go_ref_local_decl("outside", &r, &ctx, &memo).unwrap();
    let typed = resolve_go_values::go_declared_value_type(&parameter, file, &index, &ctx, &memo, 0).unwrap().unwrap();
    assert_eq!(typed.text, "http.Flusher");
    assert!(resolve_go_values::go_valued_has_no_project_methods(&typed, &ctx, &memo));
    assert!(resolve_go_values::go_local_value_of("outside", &parameter, &r, &ctx, &memo).is_none());
    let asserted = resolve_go_qualifiers::go_ref_local_decl("local", &r, &ctx, &memo).unwrap();
    assert!(resolve_go_values::go_local_value_of("local", &asserted, &r, &ctx, &memo).is_some());
}
