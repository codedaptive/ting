// codechi:test rit
use super::super::open_delta_handles::open_delta_handles;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::kit_hits;

#[test]
fn reopening_keeps_what_the_delta_holds() {
    let dir = TempDir::new("delta-handles-reopen");
    let sidecar = dir.join("ccting-search.db");
    let delta = open_delta_handles(&sidecar).unwrap();
    delta.store.index("n1", &["word".to_string()]).unwrap();
    drop(delta);
    let delta = open_delta_handles(&sidecar).unwrap();
    assert_eq!(delta.store.document_count().unwrap(), 1);
    assert_eq!(
        kit_hits(&dir.join("ccting-search-delta.db"), "word"),
        ["n1"]
    );
}
