//! Choose install targets, locations and connection modes.

mod choose_harnesses;
mod detect_harnesses;
mod harness;
mod harness_http_headers;
mod harness_mcp_path;
mod harness_skill_path;
mod install_env;
mod install_env_from_process;
mod install_location;
mod install_mode;
mod install_options;
mod install_system;
mod parse_install_args;
mod parse_uninstall_args;
mod pick_harnesses;
mod pick_mode;
mod process_install_system;
mod uninstall_options;

pub use choose_harnesses::choose_harnesses;
pub use harness::Harness;
pub use install_env::InstallEnv;
pub use install_location::InstallLocation;
pub use install_mode::InstallMode;
pub use install_options::InstallOptions;
pub use install_system::InstallSystem;
pub use parse_install_args::parse_install_args;
pub use parse_uninstall_args::parse_uninstall_args;
pub use pick_mode::pick_mode;
pub use uninstall_options::UninstallOptions;

#[cfg(feature = "test-support")]
pub mod fake_install_system;
