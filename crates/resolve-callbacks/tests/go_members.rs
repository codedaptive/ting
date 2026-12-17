use resolve_base_model::{test_support::uref, types::ResolvedBy};
use shared_model::fixtures::node;
use resolve_base_resolver::JsImportResolver;
use resolve_callbacks::resolve_function_ref;
use resolve_context_memory::{context_of, graph};
use shared_model::{Language::Go, NodeKind::*, ReferenceKind};

#[test]
fn go_method_values_require_a_unique_matching_owner() {
    let method = |id| node(id, Method, "run", "Box::run", "file", Go, 1);
    let owner = |file| node(file, Struct, "Box", "Box", file, Go, 1);
    let lookup = |receiver: &str, nodes| {
        let r = uref("caller", &format!("{receiver}.run"), ReferenceKind::FunctionRef, "file", Go, 1);
        resolve_function_ref(&r, &context_of(nodes), &Default::default(), &JsImportResolver::new())
    };
    let hit = lookup("box", vec![method("first")]).unwrap();
    assert_eq!((hit.target_node_id.as_str(), hit.confidence), ("first", 0.8));
    assert!(lookup("other", vec![method("first")]).is_none());
    assert!(lookup("box", vec![method("first"), method("second")]).is_none());
    assert!(lookup("Box", vec![]).is_none());
    assert!(lookup("Box", vec![owner("a"), owner("b"), method("first")]).is_none());
    assert!(lookup("Box", vec![method("caller")]).is_none());
}

#[test]
fn go_method_values_respect_declarations_and_field_chains() {
    let file = "main.go";
    let text = "package main\nimport \"net/http\"\ntype Box struct {\n item *Item\n}\n\
        type Item struct{}\nfunc (i *Item) Run() {}\nfunc f(box *Box, x *Item, y any, outside http.Flusher, literal []Item) {\n\
        local := y.(Item)\nremote := y.(http.Flusher)\n_ = box.item.Run\n}";
    let mut owner = node("box", Struct, "Box", "Box", file, Go, 3);
    owner.end_line = 5;
    let ctx = graph(vec![owner, node("item", Struct, "Item", "Item", file, Go, 6),
        node("method", Method, "Run", "Item::Run", file, Go, 7),
        node("f", Function, "f", "f", file, Go, 8)], &[(file, text)], &[]);
    let memo = Default::default();
    let lookup = |base: &str| {
        let mut r = uref("f", &format!("{base}.Run"), ReferenceKind::FunctionRef, file, Go, 11);
        r.column = 4;
        resolve_function_ref(&r, &ctx, &memo, &JsImportResolver::new())
    };
    for base in ["x", "Item", "local"] {
        let found = lookup(base).unwrap();
        assert_eq!((found.target_node_id.as_str(), found.confidence, found.resolved_by),
            ("method", 0.9, ResolvedBy::FunctionRef));
    }
    let found = lookup("box.item").unwrap();
    assert_eq!((found.target_node_id.as_str(), found.confidence, found.resolved_by),
        ("method", 0.85, ResolvedBy::InstanceMethod));
    for base in ["literal", "remote", "outside", "box.unknown"] {
        assert_eq!(lookup(base), None, "{base}");
    }
}
