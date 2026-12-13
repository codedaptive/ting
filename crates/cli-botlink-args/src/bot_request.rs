//! A parsed botLink command line.

use super::bot_http::BotHttp;
use super::bot_verb::BotVerb;
use std::path::PathBuf;

/// What `<program> botlink` was asked to do: the operation, and how to reach the server. `socket` is the server
/// socket `--socket` named (already checked to be a local socket path or pipe name); `http` is the HTTP address
/// `--http` chose (already checked to be local). At most one of them is set; with neither, the machine server of
/// the state dir is found or started on its socket.
#[derive(Debug, Clone, PartialEq)]
pub struct BotRequest {
    pub verb: BotVerb,
    pub socket: Option<PathBuf>,
    pub http: Option<BotHttp>,
}
