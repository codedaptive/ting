use std::io::ErrorKind;
use std::path::Path;
use std::time::SystemTime;

use ::source_files::{hash_content, indexed_text, read_bounded_source, stat_of, SourceStat};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DiskContent {
    pub stat: SourceStat,
    pub hashed_at: i64,
    pub hash: Option<String>,
}

pub(super) fn disk_content_hash(root: &Path, path: &str) -> Result<Option<DiskContent>, String> {
    let absolute = root.join(path);
    let stat = std::fs::metadata(&absolute)
        .ok()
        .filter(|m| m.is_file())
        .map(|m| stat_of(&m, m.len()))
        .unwrap_or(SourceStat { size: 0, modified_at: 0 });
    let hashed_at = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis();
    let source = match read_bounded_source(&absolute) {
        Ok(source) => source,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    Ok(Some(DiskContent {
        stat,
        hashed_at: i64::try_from(hashed_at).unwrap_or_default(),
        hash: indexed_text(path, &source).map(|text| hash_content(&text)),
    }))
}
