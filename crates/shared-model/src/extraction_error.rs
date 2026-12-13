//! `ExtractionError`: an error or warning raised while extracting a file.

use serde::{Deserialize, Serialize};

use super::severity::Severity;

/// An error during code extraction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractionError {
    /// The error message.
    pub message: String,
    /// File where the error occurred.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    /// Line, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Column, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
    /// Error or warning.
    pub severity: Severity,
    /// A code for categorizing the error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}
