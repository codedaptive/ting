use resolve_base_model::context::MemoryContext;
use resolve_class_calls::ClassSearch;
use resolve_language_fake::{call, graph_node, LocalNames};
use resolve_method_guesses::{
    capitalized_receiver_strategy, class_receiver_strategy, method_name_strategy, receiver_name_guesses,
};
use shared_model::{Language, NodeKind};

#[test]
fn declared_class_precedes_capitalization_and_lone_method() {
    let lang = Language::Kotlin;
    let rule = LocalNames(lang);
    let mut class = graph_node("box", "file", lang);
    class.kind = NodeKind::Class;
    class.name = "Box".into();
    class.qualified_name = "Box".into();
    let mut own = graph_node("own", "file", lang);
    own.name = "unpack".into();
    own.qualified_name = "Box::unpack".into();
    let mut ctx = MemoryContext::default();
    ctx.add_node(class.clone());
    ctx.add_node(own);
    let search = ClassSearch { visible: &|_| true, supertypes: &|_| vec![] };
    let r = call("Box.unpack", lang);
    let found = class_receiver_strategy("Box", "unpack", &r, &ctx, &search, &rule).unwrap();
    assert_eq!(found.confidence, 0.85);
    assert!(!found.by_name);
    assert_eq!(receiver_name_guesses("Box", "unpack", true, &r, &ctx, &search, &[&rule], &rule), Some(found));
    assert!(capitalized_receiver_strategy("Box", "unpack", &r, &ctx, &search, &rule).is_none());
    let capitalized = capitalized_receiver_strategy("box", "unpack", &r, &ctx, &search, &rule).unwrap();
    assert_eq!(capitalized.confidence, 0.8);
    assert!(capitalized.by_name);
    assert!(method_name_strategy("box", "missing", &r, &ctx, &search, &[&rule], &rule).is_none());
    assert!(receiver_name_guesses("External", "unpack", true, &r, &ctx, &search, &[&rule], &rule).is_none());
}

#[test]
fn method_guesses_exclude_recursion_and_inaccessible_methods() {
    let lang = Language::Java;
    let rule = LocalNames(lang);
    let mut ctx = MemoryContext::default();
    let mut r = call("other.run", lang);
    ctx.add_node(graph_node("target", "file", lang));
    let open = ClassSearch { visible: &|_| true, supertypes: &|_| vec![] };
    let hidden = ClassSearch { visible: &|_| false, ..open };
    let lookup = |reference: &resolve_base_model::types::UnresolvedRef, search: &ClassSearch<'_>| {
        method_name_strategy("other", "run", reference, &ctx, search, &[&rule], &rule)
    };
    let answer = lookup(&r, &open).unwrap();
    assert_eq!(answer.confidence, 0.7);
    assert_eq!(answer.target_node_id, "target");
    assert!(answer.by_name);
    assert!(lookup(&r, &hidden).is_none());
    r.from_node_id = "target".into();
    assert!(lookup(&r, &open).is_none());
    assert!(capitalized_receiver_strategy("", "run", &r, &ctx, &open, &rule).is_none());
}
