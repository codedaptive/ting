use std::path::Path;

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;

pub(super) fn is_foreign_db_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
        && probe_schema(path) == SchemaProbeResult::NotSqlite
}
