//! The blast report under a session focus: dependents inside the focus stay in `modules`, the rest move to
//! `outside_focus`.

mod split_report_by_focus;
pub use split_report_by_focus::split_report_by_focus;
