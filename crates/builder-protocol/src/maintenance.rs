use serde::{Deserialize, Serialize};

/// Every step of one window, in execution order, including failures and unavailable steps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceReport {
    pub steps: Vec<MaintenanceStep>,
}

/// The job kind's wire name and outcome, with an index root only for a WAL truncate step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceStep {
    pub step: String,
    pub root: Option<String>,
    pub outcome: StepOutcome,
}

/// A completed step, a failed step, or a step whose required public seam is not available.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StepOutcome {
    Done(String),
    Failed(String),
    NotAvailable(String),
}
