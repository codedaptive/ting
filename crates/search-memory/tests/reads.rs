use search_api::contracts;
use search_memory::MemorySearch;

#[test]
fn reads() {
    contracts::reads(&MemorySearch::new(vec![contracts::definition()]).with_tokens(Default::default()));
}

#[test]
fn indexed() {
    let search = MemorySearch::new(vec![contracts::documented()])
        .with_tokens(["orchard".into()].into()).with_sidecar();
    contracts::indexed(&search);
}

#[test]
fn failed_context_search() {
    use search_api::ContextRead;
    let mut search = MemorySearch::new(vec![contracts::definition()]);
    search.fail_context_search("unreadable sidecar");
    assert_eq!(search.context_search_nodes("parseWidget", &[], 1).unwrap_err(), "unreadable sidecar");
    assert_eq!(search.context_exact_matches(&["parseWidget".into()], &[], 1).unwrap()[0].node.id, "parse");
}
