// codechi:test rit
//! Store-backed tests for closing an interrupted index state.

mod integration {
    use super::super::close_index_state::close_index_state;
    use super::super::engine_test_support::hand_store;
    use crate::status_facts::INDEX_STATE_KEY;

    #[test]
    fn rit_close_index_state_returns_complete_only_for_indexing() {
        // Fork 4fdda779 src/index.ts:1866-1868. (row, the stored state, the pair returned)
        let rows: [(&str, Option<&str>, Option<(&str, &str)>); 6] = [
            ("indexing becomes complete", Some("indexing"), Some(("index_state", "complete"))),
            ("complete is left", Some("complete"), None),
            ("failed is left", Some("failed"), None),
            ("partial is left", Some("partial"), None),
            ("an unrecognized state is left", Some("unrecognized"), None),
            ("an absent state stays absent", None, None),
        ];
        for (i, (row, stored, expected)) in rows.into_iter().enumerate() {
            let (_dir, store) = hand_store(&format!("close-index-{i}"), &[], &[]);
            if let Some(state) = stored {
                store.set_metadata(INDEX_STATE_KEY, state, 1).unwrap();
            }
            assert_eq!(close_index_state(&store), expected, "{row}");
            assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), stored, "{row}: nothing is written");
        }
    }
}
