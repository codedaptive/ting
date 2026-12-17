// codechi:test zit
use super::{parse_index_state, IndexState};

macro_rules! state_test {
    ($name:ident, $raw:expr, $expected:expr) => {
        #[test]
        fn $name() {
            // fork index.ts:2184-2189
            assert_eq!(parse_index_state($raw), $expected);
        }
    };
}

state_test!(zut_indexing, Some("indexing"), Some(IndexState::Indexing));
state_test!(zut_complete, Some("complete"), Some(IndexState::Complete));
state_test!(zut_partial, Some("partial"), Some(IndexState::Partial));
state_test!(zut_failed, Some("failed"), Some(IndexState::Failed));
state_test!(zut_absent, None, None);
state_test!(zut_empty, Some(""), None);
state_test!(zut_uppercase, Some("Complete"), None);
state_test!(zut_unknown, Some("done"), None);
