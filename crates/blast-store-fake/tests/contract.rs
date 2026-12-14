use blast_store_fake::FakeStore;

#[test]
fn fake_satisfies_blast_contract() {
    blast_store_api::contracts::blast_store(|nodes, edges| FakeStore { nodes, edges, ..Default::default() });
}
