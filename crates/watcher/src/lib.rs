//! File watching, watch policy and project scan configuration.

pub use watcher_bursts::ChangeSet;
pub use watcher_events::WatchStartError;
pub use watcher_policy::{
    detect_wsl, is_windows_drive_mount, parse_debounce_env, watch_disabled_reason, WatchOptions, WatchProbe,
};
pub use watcher_runtime::FileWatcher;
pub use watcher_scope::{is_in_data_folder, is_scope_file, project_index};
pub use project_index::{project_scan_config, project_scan_config_in};
