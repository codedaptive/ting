// codechi:test rit
use super::{StoreFacts, SuspectFacts};
use super::test_reads::FakeReads;
use resolve_base::context::MemoryContext;
use std::path::Path;
use store::StoreError;

#[test]
fn unit_a_take_error_returns_the_first_error_once() {
    let reads = FakeReads { fail_name: true, ..Default::default() };
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    facts.definitions("f", "rust");
    assert!(matches!(facts.take_error(), Some(StoreError::NoIndex { path }) if path == Path::new("name-error")));
    assert!(facts.take_error().is_none());
}

#[test]
fn unit_a_take_error_drops_a_second_failure_while_one_is_kept() {
    let reads = FakeReads { fail_name: true, fail_file: true, ..Default::default() };
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    facts.definitions("f", "rust");
    facts.imports("a.rs");
    assert!(matches!(facts.take_error(), Some(StoreError::NoIndex { path }) if path == Path::new("name-error")));
    assert!(facts.take_error().is_none());
}

#[test]
fn unit_a_take_error_keeps_a_new_failure_after_the_last_was_taken() {
    let reads = FakeReads { fail_name: true, fail_file: true, ..Default::default() };
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    facts.definitions("f", "rust");
    assert!(facts.take_error().is_some());
    facts.imports("a.rs");
    assert!(matches!(facts.take_error(), Some(StoreError::InvalidPath { path }) if path == Path::new("file-error")));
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
