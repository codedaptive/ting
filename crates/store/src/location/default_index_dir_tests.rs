// codechi:test zut
//! The default index folder name is available through the location bridge.

#[test]
fn the_public_default_is_ccting() {
    let default: &str = crate::location::DEFAULT_INDEX_DIR;
    assert_eq!(default, ".ccting");
}
