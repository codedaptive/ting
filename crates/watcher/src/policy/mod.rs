mod detect_wsl;
mod is_windows_drive_mount;
mod parse_debounce_env;
mod watch_disabled_reason;
mod watch_gate;
mod watch_gate_of;
mod watch_probe;
mod watch_probe_var;
mod watch_turned_off;
pub use detect_wsl::detect_wsl;
pub use is_windows_drive_mount::is_windows_drive_mount;
pub use parse_debounce_env::parse_debounce_env;
pub use watch_disabled_reason::watch_disabled_reason;
pub use watch_gate::WatchGate;
pub use watch_gate_of::watch_gate_of;
pub use watch_probe::WatchProbe;
pub use watch_turned_off::watch_turned_off;
#[cfg(test)]
mod detect_wsl_tests;
#[cfg(test)]
mod is_windows_drive_mount_tests;
#[cfg(test)]
mod parse_debounce_env_tests;
#[cfg(test)]
mod watch_disabled_reason_tests;
#[cfg(test)]
mod watch_gate_of_tests;
#[cfg(test)]
mod watch_probe_var_tests;
#[cfg(test)]
mod watch_turned_off_tests;
