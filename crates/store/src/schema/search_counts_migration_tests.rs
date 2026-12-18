// codechi:test zut
use super::search_counts_migration::search_counts_migration;

#[test]
fn steps_from_version_two_to_three() {
    let migration = search_counts_migration();
    assert_eq!((migration.from_version, migration.to_version), (2, 3));
}
