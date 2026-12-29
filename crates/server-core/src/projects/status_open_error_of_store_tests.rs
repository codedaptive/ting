// codechi:test zut
use super::StatusOpenError;
use ::store::StoreError;

#[test]
fn missing_index_is_not_busy_even_when_the_message_mentions_a_lock() {
    let err = StoreError::NoIndex {
        path: "database is locked/ccting.db".into(),
    };
    let error = StatusOpenError::of_store("cannot open database is locked/ccting.db".into(), &err);
    assert_eq!(error.message, "cannot open database is locked/ccting.db");
    assert!(!error.busy);
}
