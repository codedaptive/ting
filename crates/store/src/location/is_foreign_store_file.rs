use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use super::header_verdict::HeaderVerdict;
use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use super::sidecar_path::sidecar_path;
use super::sqlite_header_verdict::sqlite_header_verdict;
use super::INSTALL_KEY_FILE;

pub(super) fn is_foreign_store_file(path: &Path, may_probe: bool) -> bool {
    if !std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0) {
        return false;
    }
    let Ok(head) = file_head(path) else {
        return true;
    };
    match sqlite_header_verdict(&head) {
        HeaderVerdict::ValidSqlite => false,
        HeaderVerdict::InvalidSqlite => true,
        HeaderVerdict::NoSqliteHeader => {
            !may_probe
                || !std::fs::symlink_metadata(path.with_file_name(INSTALL_KEY_FILE)).is_ok_and(|metadata| metadata.is_file())
                || ["-journal", "-wal"].iter().any(|side| std::fs::symlink_metadata(sidecar_path(path, side)).is_ok())
                || !matches!(probe_schema(path), SchemaProbeResult::Schema | SchemaProbeResult::NoSchema)
        }
    }
}

fn file_head(path: &Path) -> io::Result<Vec<u8>> {
    let mut head = Vec::new();
    File::open(path)?.take(100).read_to_end(&mut head)?;
    Ok(head)
}
