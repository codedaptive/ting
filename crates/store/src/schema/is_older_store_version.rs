use super::store_schema_version::STORE_SCHEMA_VERSION;

pub(crate) fn is_older_store_version(version: i32) -> bool {
    0 < version && version < STORE_SCHEMA_VERSION
}
