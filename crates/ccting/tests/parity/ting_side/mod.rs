//! Tests of the Ting side of the tool adapter (tool/ting.sh and its helpers) and of the
//! 80-session measure's driver, sampler and installer, each driven with fakes in place of the real programs.
mod adapter_run;
mod alive;
mod botlink_json;
mod detached_holder;
mod detached_sleep;
mod fake_bin;
mod fake_call;
mod fake_calls;
mod last_line;
mod leftovers;
mod mcp_result;
mod query_row;
mod run_adapter;
mod side_dir;
mod side_env;
mod side_path;

pub use adapter_run::AdapterRun;
pub use alive::alive;
pub use botlink_json::botlink_json;
pub use detached_holder::detached_holder;
pub use detached_sleep::detached_sleep;
pub use fake_calls::fake_calls;
pub use last_line::last_line;
pub use leftovers::Leftovers;
pub use mcp_result::mcp_result;
pub use query_row::query_row;
pub use run_adapter::run_adapter;
pub use side_dir::side_dir;
pub use side_env::side_env;
pub use side_path::side_path;

mod bin_validation_tests;
mod exit_grace_tests;
mod index_init_tests;
mod many_sessions_tests;
mod passthrough_tests;
mod prepare_upstream_tests;
mod query_mapping_tests;
mod rss_sample_tests;
mod scenario_verbs_tests;
mod session_env_tests;
mod signal_stderr_tests;
mod skipped_tests;
mod stop_tests;
mod unwrap_tests;
mod version_tests;
