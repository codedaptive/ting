// codechi:test zit
use super::{
    FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY, NOT_INDEXED_IGNORED_DATA_KEY,
    NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_DATA_KEY, NOT_INDEXED_PASSED_OVER_KEY,
    RESOLVER_FRAMEWORKS_AT_INDEX_KEY,
};

#[test]
fn zut_frameworks_at_index_key() {
    // fork index.ts:151-152
    assert_eq!(FRAMEWORKS_AT_INDEX_KEY, "frameworks_at_index");
}

#[test]
fn zut_index_state_key() {
    // fork index.ts:2185
    assert_eq!(INDEX_STATE_KEY, "index_state");
}

#[test]
fn zut_frameworks_since_index_key() {
    // fork index.ts:157
    assert_eq!(FRAMEWORKS_SINCE_INDEX_KEY, "frameworks_since_index");
}

#[test]
fn zut_resolver_frameworks_at_index_key() {
    // fork index.ts:165
    assert_eq!(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, "resolver_frameworks_at_index");
}

#[test]
fn zut_not_indexed_keys() {
    // server spec rule 46
    assert_eq!(
        (
            NOT_INDEXED_PASSED_OVER_KEY,
            NOT_INDEXED_PASSED_OVER_DATA_KEY,
            NOT_INDEXED_IGNORED_DATA_KEY,
            NOT_INDEXED_IGNORED_PATHS_KEY
        ),
        (
            "not_indexed_passed_over",
            "not_indexed_passed_over_data",
            "not_indexed_ignored_data",
            "not_indexed_ignored_paths"
        )
    );
}
