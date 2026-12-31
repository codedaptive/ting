// codechi:test zut
use super::canonical_config_key::canonical_config_key;

// Fork java.ts:524-529.
#[test]
fn zut_relaxed_keys_keep_dots_and_remove_hyphens_and_underscores() {
    assert_eq!(canonical_config_key("App.CACHE-list_user"), "app.cachelistuser");
}
