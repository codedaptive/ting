// codechi:test zut
use persistence_kit::SchemaOperation;

use super::fresh_store_ddl::fresh_store_ddl;
use super::STORE_SCHEMA_VERSION;

#[test]
fn zut_fresh_store_ddl_creates_synthesis_inputs() {
    let step = fresh_store_ddl();
    assert_eq!((step.from_version, step.to_version), (0, STORE_SCHEMA_VERSION));
    assert!(matches!(
        step.operations.as_slice(),
        [SchemaOperation::Custom { sqlite: Some(sql), postgresql: None }]
            if sql.contains("CREATE TABLE IF NOT EXISTS synthesis_inputs")
    ));
}
