// codechi:test zut
use super::MODULE_CONFIG_METADATA_KEY;

#[test]
fn zut_metadata_key_is_the_forks_snapshot_key() {
    // The fork stores the snapshot under this key (src/index.ts:150); existing indexes carry it.
    assert_eq!(MODULE_CONFIG_METADATA_KEY, "module_config_snapshot");
}
