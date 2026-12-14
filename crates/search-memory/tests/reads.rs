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
