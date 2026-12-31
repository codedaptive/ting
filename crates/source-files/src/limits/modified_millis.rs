use std::fs::Metadata;
use std::time::UNIX_EPOCH;

pub(crate) fn modified_millis(metadata: &Metadata) -> Option<i64> {
    let since = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(since.as_millis()).ok()
}
