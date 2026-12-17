//! The client peers of an HTTP session, from its `initialize` POST's headers.

use server_host_proxy::daemon::ClientPeers;
use ::session_focus::focus::MAX_FOCUS_ENTRIES;
use std::path::PathBuf;

/// The peers an `initialize` POST's `Ccting-Launch-Dir`, `Ccting-Focus` and `Ccting-Tools` header
/// values give (None: the header is absent), so that `session_for_peers` scopes the HTTP session as it scopes a
/// socket client whose hello carried the same values. A header carries one string where a hello carries a JSON
/// array, so the focus is split on commas, each entry trimmed and empty ones dropped (this code's choice: the
/// header's form is only `<dir>,<dir>`). The rest follow `parse_client_hello_line`: a launch dir that is not
/// absolute reads as absent; the focus is kept only with at most `MAX_FOCUS_ENTRIES` entries; the tools value
/// is kept as given, so a blank one is told no allowlist (the default surface, not the server process's own)
/// and an absent one leaves the server process's own. An HTTP session is never a control session (`control`
/// false), and it has no client process for the dead-client sweep to watch, so `pid` is 0 and `host_pid` None.
pub fn peers_from_headers(
    launch_dir: Option<&str>,
    focus: Option<&str>,
    tools: Option<&str>,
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
        session: None,
        savings_line: false,
        control: false,
    }
}
