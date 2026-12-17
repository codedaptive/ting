// codechi:test zit
// Pure: it calls only `index::index_state_value`, so it is a unit test. It sits in `tests/` because only an
// outside crate can prove the function is public at the crate root; `mod unit` puts it in the unit group.
mod unit {
    #[test]
    fn zut_index_state_value_is_reachable_from_the_crate_root() {
        assert_eq!(index::index_state_value(index::IndexState::Indexing), "indexing");
        assert_eq!(index::index_state_value(index::IndexState::Complete), "complete");
        assert_eq!(index::index_state_value(index::IndexState::Partial), "partial");
        assert_eq!(index::index_state_value(index::IndexState::Failed), "failed");
    }
}
