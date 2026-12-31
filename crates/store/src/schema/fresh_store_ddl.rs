use persistence_kit::{Migration, SchemaOperation};

use super::STORE_SCHEMA_VERSION;

const SQL: &str = "CREATE TABLE IF NOT EXISTS synthesis_inputs (file_path TEXT PRIMARY KEY REFERENCES files(path) ON DELETE CASCADE);";

pub(super) fn fresh_store_ddl() -> Migration {
    Migration {
        from_version: 0,
        to_version: STORE_SCHEMA_VERSION,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some(SQL.to_string()),
            postgresql: None,
        }],
    }
}
