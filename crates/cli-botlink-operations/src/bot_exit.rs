//! The exit codes of `<program> botlink`, the program being `PROGRAM_NAME`.

/// The process exit code of one botLink operation, as the table of mootx01's botLink spec (section 4): the
/// caller tells a tool that ran and failed (`ToolError`) from a dead hop (`Transport`) without parsing prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotExit {
    /// An MCP result with `isError` false or absent; stdout is the result.
    Ok = 0,
    /// A transport, server or reply failure: stdout is `{"ok":false,"error":...}`, or for `rpc` the reply
    /// frame that carries a JSON-RPC `error`.
    Transport = 1,
    /// The tool ran and answered `isError: true`; stdout is its result, still parseable.
    ToolError = 2,
    /// Bad arguments or a refused server address; nothing was sent. Stdout is `{"ok":false,"error":...}`.
    Usage = 64,
}
