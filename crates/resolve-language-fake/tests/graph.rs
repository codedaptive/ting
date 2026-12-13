use resolve_base_model::context::MemoryContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef};
use resolve_language_api::{Decision, LanguageResolver};
use resolve_language_fake::{call, graph_node, LocalNames};
use shared_model::Language;

#[test]
fn lookup_needs_a_unique_target_of_the_registered_language() {
    let rule = LocalNames(Language::Java);
    let mut graph = MemoryContext::default();
    let dot = call(".run", rule.0);
    let bang = call("run!", rule.0);
    graph.add_node(graph_node("foreign", "file", Language::Go));
    assert_eq!(rule.before_name(&dot, &graph), Decision::Answer(None));
    graph.add_node(graph_node("local", "file", rule.0));
    let hit = |r| Some(ResolvedRef::new(r, "local", 1.0, ResolvedBy::ExactMatch));
    assert_eq!(rule.before_name(&dot, &graph), Decision::Answer(hit(&dot)));
    assert_eq!(rule.priority(&bang, &graph), Some(hit(&bang)));
    graph.add_node(graph_node("second", "other", rule.0));
    assert_eq!(rule.priority(&bang, &graph), Some(None));
    assert_eq!(rule.scope(&call("@run", rule.0), &graph), Some(vec!["local".to_owned()]));
}

#[test]
fn local_rules_use_files_lines_and_abstract_declarations() {
    let rule = LocalNames(Language::Java);
    let ctx = MemoryContext::default();
    let r = call("run", rule.0);
    let mut first = graph_node("first", "file", rule.0);
    let mut last = graph_node("last", "file", rule.0);
    last.start_line = 3;
    let rules = rule.name_rules(&r, &ctx, false);
    let admits = rules.admits.unwrap();
    assert!(admits(&first));
    assert!(!admits(&graph_node("other", "elsewhere", rule.0)));
    assert_eq!(rules.order.unwrap()(vec![last.clone(), first.clone()]), [first.clone(), last]);
    first.is_exported = Some(false);
    assert!(!rule.importable(&first, &ctx));
    assert!(rule.reachable(&first, &r, &ctx));
    first.file_path = "other".into();
    assert!(!rule.reachable(&first, &r, &ctx));
    first.is_abstract = Some(true);
    assert!(!rule.fuzzy_target(&first, &ctx));
}

#[test]
fn method_lookup_uses_the_graph() {
    let ctx = MemoryContext::default();
    let rule = LocalNames(Language::Java);
    let owner = graph_node("child", "file", rule.0);
    ctx.record_unresolved_supertype("child", "Box");
    assert_eq!(rule.conformances(&owner, &ctx), ["Box"]);
    let mut hidden = graph_node("other", "file", rule.0);
    hidden.is_abstract = Some(true);
    let methods = rule.typed_methods(vec![hidden, owner.clone()], "Box", &ctx);
    assert_eq!(methods, [owner]);
}
