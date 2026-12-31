mod fault;
mod fault_log;
mod fault_log_env;
mod fault_log_line;
mod fault_log_target;
mod fault_reason;
mod file_fault_log;
mod new;
mod reclaimed_holder_fault;
mod record;
mod target;
mod word;

pub use fault::Fault;
pub use fault_log::FaultLog;
pub use fault_log_env::FAULT_LOG_ENV;
pub use fault_log_line::fault_log_line;
pub use fault_log_target::fault_log_target;
pub use fault_reason::FaultReason;
pub use file_fault_log::FileFaultLog;
pub use reclaimed_holder_fault::reclaimed_holder_fault;
pub use target::FaultLogTarget;

#[cfg(any(test, feature = "test-support"))]
mod faults;
#[cfg(any(test, feature = "test-support"))]
mod record_fault;
#[cfg(any(test, feature = "test-support"))]
mod recording_fault_log;
#[cfg(any(test, feature = "test-support"))]
pub use recording_fault_log::RecordingFaultLog;

#[cfg(test)]
mod fault_log_line_tests;
#[cfg(test)]
mod fault_log_target_tests;
#[cfg(test)]
mod fault_reason_tests;
#[cfg(test)]
mod reclaimed_holder_fault_tests;
