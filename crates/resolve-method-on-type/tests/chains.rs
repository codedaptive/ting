use resolve_base_model::context::MemoryContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef};
use resolve_language_fake::{call, graph_node};
use resolve_method_on_type::*;
use shared_model::{Language, NodeKind, ReferenceKind};

#[test]
fn factory_without_return_rebinds_the_bare_go_result() {
    let ctx = MemoryContext::default();
    let r = call("New().run", Language::Go);
    let rule = resolve_language_fake::LocalNames(r.language);
    let search = TypeSearch { memo: &Default::default(), resolver: Some(&rule) };
    let result = match_chain(&r, &ctx, search, &|bare| {
        assert_eq!(bare.reference_name, "run");
        Some(ResolvedRef::new(bare, "target", 0.8, ResolvedBy::ExactMatch))
    }).unwrap();
    assert_eq!(result.original, r);
    assert_eq!(result.target_node_id, "target");
    assert!(match_scoped_call_chain(&r, &ctx, search).is_none());
    let unsupported = call("New().run", Language::Ruby);
    assert!(match_chain(&unsupported, &ctx, search, &|_| panic!()).is_none());
}

#[test]
fn rust_factory_self_requires_a_method_on_its_own_type() {
    let mut ctx = MemoryContext::default();
    let r = call("Box::new().run", Language::Rust);
    let rule = resolve_language_fake::LocalNames(r.language);
    let search = TypeSearch { memo: &Default::default(), resolver: Some(&rule) };
    let mut factory = graph_node("new", "file", r.language);
    factory.name = "new".into();
    factory.qualified_name = "Box::new".into();
    factory.return_type = Some("self".into());
    ctx.add_node(factory);
    assert!(match_scoped_call_chain(&r, &ctx, search).is_none());
    ctx.add_node(graph_node("target", "file", r.language));
    let hit = match_chain(&r, &ctx, search, &|_| panic!()).unwrap();
    assert_eq!(hit.target_node_id, "target");
    assert_eq!(hit.confidence, 0.85);
}

#[test]
fn class_pins_and_supertype_generations_control_the_search() {
    let mut ctx = MemoryContext::default();
    let mut r = call("box.run", Language::Typescript);
    let rule = resolve_language_fake::LocalNames(r.language);
    let search = TypeSearch { memo: &Default::default(), resolver: Some(&rule) };
    let by = ResolvedBy::InstanceMethod;
    ctx.add_node(graph_node("other", "elsewhere", Language::Go));
    ctx.add_node(graph_node("first", "file", r.language));
    ctx.add_node(graph_node("second", "import", Language::Javascript));
    assert_eq!(methods_of("Box", "run", &r, &ctx).len(), 2);
    let lookup = |file| resolve_method_on_pinned_type("Box", "run", &r, &ctx, search, 0.9, by, file).unwrap();
    assert_eq!(lookup(Some("import")).target_node_id, "second");
    assert_eq!(lookup(Some("missing")).target_node_id, "first");
    r.reference_kind = ReferenceKind::FunctionRef;
    assert!(resolve_method_on_type("Box", "run", &r, &ctx, search, 0.9, by).is_none());
    for name in ["Child", "Box"] {
        let mut n = graph_node(name, "file", r.language);
        n.kind = NodeKind::Class;
        n.name = name.into();
        ctx.add_node(n);
    }
    assert!(supertype_names("Child", r.language, &ctx, search).is_empty());
    ctx.record_supertype("Child", "Box");
    assert_eq!(supertype_names("Child", r.language, &ctx, search), ["Box"]);
}

#[test]
fn resolver_conformances_and_overload_filters_precede_ambiguity() {
    let mut ctx = MemoryContext::default();
    let mut r = call("child.run", Language::Java);
    r.reference_kind = ReferenceKind::FunctionRef;
    let mut child = graph_node("child", "file", r.language);
    child.name = "Child".into();
    child.kind = NodeKind::Class;
    ctx.add_node(child);
    ctx.record_unresolved_supertype("child", "Box");
    let mut abstract_method = graph_node("abstract", "file", r.language);
    abstract_method.is_abstract = Some(true);
    ctx.add_node(abstract_method);
    ctx.add_node(graph_node("concrete", "other", r.language));
    let rule = resolve_language_fake::LocalNames(r.language);
    let search = TypeSearch { memo: &Default::default(), resolver: Some(&rule) };
    let hit = resolve_method_on_type("Child", "run", &r, &ctx, search, 0.9, ResolvedBy::InstanceMethod);
    assert_eq!(hit.unwrap().target_node_id, "concrete");
}
