//! `READ_ONLY_SYNC_ERROR`: the sync error of a fresh wait with no one to sync the index (fork 4fdda779
//! checkpoint.ts:279).

/// A wait with files pending and no sync handle, or a handle with no builder, reports this: the session can only
/// read the index.
pub const READ_ONLY_SYNC_ERROR: &str = "this session holds the index read-only";
