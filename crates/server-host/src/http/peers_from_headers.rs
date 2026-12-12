use crate::daemon::ClientPeers;
use ::server_core::focus::MAX_FOCUS_ENTRIES;
use std::path::PathBuf;

pub fn peers_from_headers(
    launch_dir: Option<&str>,
    focus: Option<&str>,
    tools: Option<&str>,
    session: Option<&str>,
) -> ClientPeers {
    ClientPeers {
        pid: 0,
        host_pid: None,
        launch_dir: launch_dir.map(PathBuf::from).filter(|p| p.is_absolute()),
        focus: focus
            .map(|list| {
                list.split(',')
                    .map(str::trim)
                    .filter(|d| !d.is_empty())
                    .map(String::from)
                    .collect::<Vec<_>>()
            })
            .filter(|entries| entries.len() <= MAX_FOCUS_ENTRIES),
        tools: tools.map(String::from),
        session: session.map(String::from),
        tokens_saved: None,
        control: false,
    }
}
