// codechi:test rit
use std::sync::Arc;

use super::super::open_writer_handles::open_writer_handles;
use ::shared::test_support::TempDir;

#[test]
fn the_first_call_creates_the_delta_and_later_calls_keep_it() {
    let dir = TempDir::new("writer-handles-open-delta");
    let sidecar = dir.join("ccting-search.db");
    let delta_file = dir.join("ccting-search-delta.db");
    let mut handles = open_writer_handles(&sidecar).unwrap();
    assert!(!delta_file.exists(), "no delta before the first call");
    let first = Arc::clone(&handles.open_delta(&sidecar).unwrap().storage);
    assert!(delta_file.is_file(), "created by the first call");
    assert!(Arc::ptr_eq(&handles.open_delta(&sidecar).unwrap().storage, &first), "kept");
}
