use resolve_base_model::context::MemoryContext;
use resolve_exact::{match_by_exact_name, match_fuzzy};
use resolve_language_fake::{call, graph_node, LocalNames};
use shared_model::Language;

#[test]
fn source_scope_filters_before_confidence_is_assigned() {
    let r = call("run", Language::Java);
    let memo = Default::default();
    let go = Default::default();
    let mut graph = MemoryContext::default();
    graph.add_node(graph_node("external", "elsewhere", r.language));
    let local = LocalNames(r.language);
    let lookup = |ctx: &MemoryContext| match_by_exact_name(&r, ctx, &[&local], &memo, &go);
    assert!(lookup(&graph).is_none());
    graph.add_node(graph_node("internal", "file", r.language));
    let hit = lookup(&graph).unwrap();
    assert_eq!(hit.target_node_id, "internal");
    assert_eq!(hit.confidence, 0.9);
}

#[test]
fn candidate_language_filters_before_fuzzy_uniqueness() {
    let r = call("run", Language::Swift);
    let mut graph = MemoryContext::default();
    let mut abstract_method = graph_node("abstract", "file", Language::Java);
    abstract_method.is_abstract = Some(true);
    graph.add_node(abstract_method);
    graph.add_node(graph_node("real", "file", Language::Java));
    let go = Default::default();
    assert!(match_fuzzy(&r, &graph, &[], &go).is_none());
    let hit = match_fuzzy(&r, &graph, &[&LocalNames(Language::Java)], &go).unwrap();
    assert_eq!(hit.target_node_id, "real");
    assert_eq!(hit.confidence, 0.3);
}

#[test]
fn imported_candidates_and_winners_have_different_checks() {
    use shared_model::{EdgeKind, NodeKind};
    let mut r = call("run", Language::Swift);
    let local = LocalNames(Language::Java);
    let memo = Default::default();
    let go = Default::default();
    let mut graph = MemoryContext::default();
    let mut hidden = graph_node("near", "other", Language::Java);
    hidden.kind = NodeKind::Function;
    hidden.is_exported = Some(false);
    graph.add_node(hidden);
    assert!(match_fuzzy(&r, &graph, &[&local], &go).is_none());
    r.file_path = "other".into();
    assert_eq!(match_fuzzy(&r, &graph, &[&local], &go).unwrap().target_node_id, "near");
    r.file_path = "src/call".into();
    r.reference_kind = EdgeKind::Imports.into();
    let mut public = graph_node("public", "lib/run", Language::Java);
    public.kind = NodeKind::Function;
    graph.add_node(public);
    let hit = match_by_exact_name(&r, &graph, &[&local], &memo, &go).unwrap();
    assert_eq!(hit.target_node_id, "public");
    assert_eq!(hit.confidence, 0.5);
}
