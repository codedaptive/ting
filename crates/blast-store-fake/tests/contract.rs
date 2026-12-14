use blast_store_fake::FakeStore;

#[test]
fn fake_satisfies_blast_contract() {
    blast_store_api::contracts::blast_store(|nodes, edges| FakeStore { nodes, edges, ..Default::default() });
}

#[test]
fn file_failure_is_scoped_to_symbol_reads() {
    use blast_store_api::BlastStore;
    let store = FakeStore { fail_file: true, ..Default::default() };
    assert!(store.symbols_overlapping("a.rs", 1, 1).is_err());
    assert!(store.file_node("a.rs").unwrap().is_none());
}

#[test]
fn row_keeps_location_and_uses_id_as_name() {
    let node = blast_store_fake::node("α", "a.rs", "method", "L2-L4");
    assert_eq!((&*node.id, &*node.name, &*node.path, &*node.kind, &*node.span),
        ("α", "α", "a.rs", "method", "L2-L4"));
}
