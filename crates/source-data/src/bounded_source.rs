//! `BoundedSource`: a source file read without holding more than the size limit.

use super::SourceStat;

/// A file's stat and its bytes when they are within `MAX_SOURCE_FILE_SIZE_BYTES` (`None` for an oversize file), the
/// fork's `BoundedSource`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedSource {
    /// Size and modification time. For a file that grew past the limit during the read, the larger size seen.
    pub stat: SourceStat,
    /// The bytes, or `None` when the file is over the limit.
    pub bytes: Option<Vec<u8>>,
}
