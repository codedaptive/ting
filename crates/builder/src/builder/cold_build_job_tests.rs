// codechi:test rit
use ::index::COLD_BUILD_FILES_PER_BATCH;

#[test]
fn cold_builds_write_the_stores_bulk_bound_per_transaction() {
    assert_eq!(COLD_BUILD_FILES_PER_BATCH, 200);
}
