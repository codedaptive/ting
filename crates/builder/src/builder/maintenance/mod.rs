//! Maintenance windows: ordered steps queued at the builder's lowest priority.

mod maintenance_job;
mod maintenance_report;
mod maintenance_step;
mod release_registrations;
mod release_vanished_roots;
mod remove_gone_step;
mod run_maintenance;
mod step_outcome;
mod step_outcome_of;
mod truncate_wal_step;
pub use maintenance_report::MaintenanceReport;
pub use maintenance_step::MaintenanceStep;
pub use step_outcome::StepOutcome;
pub(super) use maintenance_job::maintenance_job;
pub(super) use run_maintenance::run_maintenance;
#[cfg(test)]
mod maintenance_report_tests;
#[cfg(test)]
mod maintenance_step_tests;
#[cfg(test)]
mod step_outcome_of_tests;
#[cfg(test)]
mod step_outcome_tests;
