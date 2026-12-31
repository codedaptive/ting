// codechi:test zut
#[test]
fn zut_cold_build_files_per_batch_matches_the_store_bulk_bound() {
    assert_eq!(crate::COLD_BUILD_FILES_PER_BATCH, 200);
}
