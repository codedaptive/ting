// codechi:test zit
use super::index_state_value;
use crate::{status_facts::parse_index_state, IndexState};

#[test]
fn zut_state_values_are_the_fork_metadata_literals() {
    // 4fdda779 src/index.ts:713, 922, 928, 937
    assert_eq!(index_state_value(IndexState::Indexing), "indexing");
    assert_eq!(index_state_value(IndexState::Complete), "complete");
    assert_eq!(index_state_value(IndexState::Partial), "partial");
    assert_eq!(index_state_value(IndexState::Failed), "failed");
}

#[test]
fn zut_state_values_round_trip_through_the_status_parser() {
    // 4fdda779 src/index.ts:2184-2189
    for state in [IndexState::Indexing, IndexState::Complete, IndexState::Partial, IndexState::Failed] {
        assert_eq!(parse_index_state(Some(index_state_value(state))), Some(state));
    }
}
