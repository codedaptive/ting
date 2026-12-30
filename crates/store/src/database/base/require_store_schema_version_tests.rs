// codechi:test zut

use crate::database::base::require_store_schema_version::require_store_schema_version;
use crate::database::StoreError;
use crate::schema::STORE_SCHEMA_VERSION;

#[test]
fn only_the_current_store_version_is_admitted() {
    assert!(require_store_schema_version(STORE_SCHEMA_VERSION).is_ok());
    for found in [STORE_SCHEMA_VERSION + 1, STORE_SCHEMA_VERSION - 1, 0] {
        assert!(
            matches!(
                require_store_schema_version(found),
                Err(StoreError::SchemaVersion { found: f, expected: STORE_SCHEMA_VERSION })
                    if f == found
            ),
            "{found}"
        );
    }
}
