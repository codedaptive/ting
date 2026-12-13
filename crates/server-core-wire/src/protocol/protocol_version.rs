//! The MCP protocol version the server claims.



/// The MCP protocol version `initialize` answers with, the one the fork claims. Tool annotations from later
/// versions are additive, so a definition may carry them under this version.
pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// The `data.errorName` of a `ccting/cliCommand` or `ccting/cliToolCall` error reply when the server finds
/// no initialized index for the request's start (and no first build in progress there: that gets the building note
/// instead, exit 0), or the CLI index gate finds that start uncovered; the CLI then prints the command's own
/// not-initialized text.
pub const NOT_INITIALIZED: &str = "notInitialized";
