use crate::test_reads::FakeReads;
use resolve_context_memory::MemoryContext;
use store::{GraphError, StoreError};
use tool_suspects_rank::SuspectFacts;
use tool_suspects_store::StoreFacts;

#[test]
fn only_the_first_error_is_saved_until_taken_and_the_next_error_is_saved_again() {
    let reads = FakeReads {
        fail_name: true,
        fail_file: true,
        ..Default::default()
    };
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    facts.definitions("f", "rust");
    facts.imports("a.rs");
    assert!(matches!(facts.take_error(), Some(StoreError::Graph(GraphError::Backend(message))) if message == (StoreError::NoIndex { path: "name-error".into() }).to_string()));
    assert!(facts.take_error().is_none());
    facts.imports("a.rs");
    assert!(matches!(facts.take_error(), Some(StoreError::Graph(GraphError::Backend(message))) if message == (StoreError::InvalidPath { path: "file-error".into() }).to_string()));
    assert!(facts.take_error().is_none());
}

#[test]
fn unit_a_take_error_is_none_when_every_read_succeeds() {
    let reads = FakeReads::default();
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    facts.definitions("f", "rust");
    facts.imports("a.rs");
    assert!(facts.take_error().is_none());
}
