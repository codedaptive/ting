// codechi:test zut
//! `text_in_chunks`: repeats dropped, chunks bounded, no values no predicate.

use persistence_kit::StoragePredicate;

use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::query::text_in_chunks::IN_CHUNK;

fn sizes(predicates: &[StoragePredicate]) -> Vec<usize> {
    predicates
        .iter()
        .map(|p| match p {
            StoragePredicate::In(_, values) => values.len(),
            other => panic!("not an IN: {other:?}"),
        })
        .collect()
}

#[test]
fn repeats_are_dropped_and_none_gives_nothing() {
    assert_eq!(sizes(&text_in_chunks("t", "c", &["a", "b", "a"])), [2]);
    assert!(text_in_chunks("t", "c", &[]).is_empty());
}

#[test]
fn chunks_stay_under_the_parameter_limit() {
    let ids: Vec<String> = (0..IN_CHUNK + 5).map(|i| i.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(sizes(&text_in_chunks("t", "c", &ids)), [IN_CHUNK, 5]);
    assert!(IN_CHUNK < 32_766);
}
