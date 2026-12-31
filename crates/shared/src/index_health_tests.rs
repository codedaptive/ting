// codechi:test zut
//! `IndexHealth` starts empty and uses camelCase keys.

use super::IndexHealth;

#[test]
fn the_default_is_empty_and_keys_are_camel_case() {
    let health = IndexHealth::default();
    assert!(health.needs_reindex.is_empty() && health.parse_errors.is_empty());
    assert_eq!(
        serde_json::to_string(&health).unwrap(),
        r#"{"needsReindex":[],"parseErrors":[]}"#
    );
}
