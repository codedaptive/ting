//! Run the builder on a pair of pipes and hold its state directory until shutdown.

mod install_stop_signals;
mod job_log_file;
mod lock;
mod options;
mod pipes;
mod run_builder;
mod startup;
mod stop;
pub use options::BuilderProcessOptions;
pub use run_builder::run_builder;
