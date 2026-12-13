//! What `serve --mcp` prints when a person runs it in a terminal.

use ::shared::PROGRAM_NAME;
use std::sync::LazyLock;

/// The fork's explanation (src/bin/codegraph.ts, `serve --mcp` with an interactive stdin), as written to
/// stderr without its colour codes. Without it a person who typed the command would see it wait silently for
/// JSON-RPC on stdin, which reads as broken; an agent's pipe is never a terminal, so agents never see it.
pub(crate) static SERVE_TTY_TEXT: LazyLock<String> = LazyLock::new(|| {
    format!(
        "
Ting MCP server

This is the MCP server your AI agent (Claude Code, Cursor, Codex, opencode, …)
starts automatically — you don't run it yourself.

It's already wired up by {PROGRAM_NAME} install. To check on things:
  {PROGRAM_NAME} status   — is this project indexed and healthy?
  {PROGRAM_NAME} daemon   — show or stop the background MCP server

(Running it directly only does something when an MCP client drives it over stdin.)
"
    )
});
