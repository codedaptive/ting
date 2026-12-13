//! Ting's identity, as ccsrvlib spells its server's files, sockets, hellos and variables from it.

use ccsrv_daemon::ToolId;

/// `ccting`: state in `~/.local/state/ccting`, the hello key `ccting`, the client key `ccting_client`, log lines
/// `[Ting daemon]`, variables `CCTING_*`, headers `Ccting-*`.
pub const TING: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};
