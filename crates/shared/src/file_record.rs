//! `FileRecord`: what the index tracks about one file.

use serde::{Deserialize, Serialize};

use super::extraction_error::ExtractionError;
use super::language::Language;

/// Metadata about a tracked file. Times are milliseconds since the epoch.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileRecord {
    /// File path relative to the project root.
    pub path: String,
    /// Content hash, for change detection.
    pub content_hash: String,
    /// Detected language.
    pub language: Language,
    /// File size in bytes.
    pub size: u64,
    /// Last modification time.
    pub modified_at: i64,
    /// When the file was last indexed.
    pub indexed_at: i64,
    /// Number of nodes extracted.
    pub node_count: u32,
    /// Extraction errors, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<ExtractionError>>,
    /// The first valid codechi:test level in the file header, if declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_level: Option<String>,
    /// Tool-generated source, decided at index time from the filename convention or a generation banner in the
    /// file's header. A relevance hint for ranking, not a filter. The fork left it unknown (`None`) on indexes built
    /// before schema v9; Tessera has no such index, so the store always writes a known value and every read gives
    /// `Some(true)` or `Some(false)` (a written `None` reads back as `Some(false)`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads_env: Option<bool>,
}

impl FileRecord {
    pub fn is_test(&self) -> bool {
        self.test_level.is_some() || crate::is_test_path(&self.path)
    }
}
