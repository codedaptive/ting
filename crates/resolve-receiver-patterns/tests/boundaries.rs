use resolve_base_model::context::MemoryContext;
use resolve_language_fake::{call, graph_node};
use resolve_receiver_patterns::*;
use shared_model::Language;

#[test]
fn declarations() {
    let check = |reader: &dyn Fn(&str) -> Vec<String>, text: &str| {
        assert!(reader(text).iter().any(|ty| ty == "Box"), "{text}");
        assert!(reader(&text.replace("thing", "other")).is_empty(), "{text}");
    };
    check(&cfml_receiver_matcher("thing").unwrap(), "thing = new Box()");
    check(&csharp_receiver_matcher("thing").unwrap(), "thing = new Box()");
    check(&dart_receiver_matcher("thing").unwrap(), "thing = Box()");
    check(&go_receiver_matcher("thing").unwrap(), "thing := &Box{}");
    check(&js_receiver_matcher("thing").unwrap(), "thing = new Box()");
    check(&lua_receiver_matcher("thing").unwrap(), "thing = Box.new()");
    check(&objc_receiver_matcher("thing").unwrap(), "Box *thing;");
    assert!(objc_receiver_matcher("thing").unwrap()("Box *thing()").is_empty());
    check(&php_receiver_matcher("thing").unwrap(), "$thing = new Box()");
    check(&python_receiver_matcher("thing").unwrap(), "thing = Box()");
    assert!(python_receiver_matcher("thing").unwrap()("thing == Box()").is_empty());
    check(&ruby_receiver_matcher("thing").unwrap(), "thing = Box.new");
    let rust = rust_receiver_matcher("thing").unwrap();
    check(&rust, "let mut thing= Box::new();");
    check(&rust, "let mut thing: Box = Box::new();");
    assert!(rust("let mut thing = Box::new();").is_empty());
    check(&swift_receiver_matcher("thing").unwrap(), "let thing: Box");
}

#[test]
fn text_limits() {
    assert_eq!(normalize_inferred_type_name("&pkg::Box<T>*").as_deref(), Some("Box"));
    for text in ["self", "nil", "", "::*"] {
        assert_eq!(normalize_inferred_type_name(text), None);
    }
    assert!(!scannable(""));
    assert!(scannable(&"😀".repeat(5000)));
    assert!(!scannable(&"😀".repeat(5001)));
}

#[test]
fn lexical_scope() {
    let mut ctx = MemoryContext::default();
    let mut r = call("thing.run", Language::Pascal);
    r.line = 4;
    assert_eq!(enclosing_scope_start_line(&r, &ctx), 1);
    assert!(pascal_local_receiver_reading("thing", &r, &ctx).is_none());
    let mut routine = graph_node("caller", &r.file_path, r.language);
    routine.start_line = 2;
    routine.end_line = 5;
    ctx.add_node(routine.clone());
    ctx.add_file(&r.file_path, "var outside\nprocedure Run;\nvar thing: TBox;\nthing.run;\nend;");
    assert_eq!(enclosing_scope_start_line(&r, &ctx), 2);
    assert!(binds_name_itself(&routine, "thing", &ctx));
    assert!(!binds_name_itself(&routine, "outside", &ctx));
    let (ty, line, _) = pascal_local_receiver_reading("thing", &r, &ctx).unwrap();
    assert_eq!((ty.as_str(), line), ("TBox", 3));
}
