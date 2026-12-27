use std::fs;

use super::file_type_kind::file_type_kind;
use crate::limits::modified_millis;
use ::shared::{EntryKind, FileMetadata, FileSourceError};

pub(super) fn disk_metadata(metadata: fs::Metadata) -> Result<FileMetadata, FileSourceError> {
    let kind = file_type_kind(metadata.file_type());
    if kind == EntryKind::Other {
        return Err(FileSourceError::NotAFile);
    }
    Ok(FileMetadata {
        kind,
        size: metadata.len(),
        modified_at: modified_millis(&metadata),
        #[cfg(unix)]
        identity: {
            use std::os::unix::fs::MetadataExt;
            Some(::shared::FileIdentity {
                device: metadata.dev(),
                inode: metadata.ino(),
            })
        },
        #[cfg(not(unix))]
        identity: None,
    })
}
