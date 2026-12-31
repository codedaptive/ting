// codechi:test rit
use super::{StoreFacts, SuspectFacts};
use super::test_reads::FakeReads;
use resolve_base::context::MemoryContext;

fn failing_reads() -> FakeReads {
    FakeReads { fail_name: true, fail_file: true, fail_ids: true, fail_edges: true, ..Default::default() }
}

#[test]
fn unit_a_new_reads_nothing_and_keeps_no_error_until_a_fact_is_asked() {
    let reads = failing_reads();
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    assert!(facts.take_error().is_none());
    assert_eq!(facts.definitions("f", "rust"), 0);
    assert!(facts.take_error().is_some());
}
