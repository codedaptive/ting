// codechi:test zut
use super::join_path::join_path;

// Fork java.ts:561-565.
#[test]
fn zut_join_normalizes_only_outer_slashes_and_supplies_root() {
    assert_eq!(join_path("/owners/", "/{ownerId}/"), "/owners/{ownerId}");
    assert_eq!(join_path("", ""), "/");
    assert_eq!(join_path("/base", ""), "/base");
}
