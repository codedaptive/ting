//! One completed maintenance window and its builder outcomes.

use ::builder_protocol::MaintenanceStep;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// A completed builder request, including its steps or request-level error.
pub struct WindowRecord {
    /// Request start in epoch milliseconds.
    pub started_at: u64,
    /// Request finish in epoch milliseconds.
    pub finished_at: u64,
    /// Ordered builder step outcomes; empty on a request-level error.
    pub steps: Vec<MaintenanceStep>,
    /// Request-level error, omitted from JSON when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
