use ::shared::PROGRAM_NAME;
use std::sync::LazyLock;

pub(crate) static SERVE_TTY_TEXT: LazyLock<String> = LazyLock::new(|| {
    format!(
        "
Ting MCP server

This is the MCP server your AI agent (Claude Code, Codex, Grok Build, opencode, …)
starts automatically — you don't run it yourself.

It's already wired up by {PROGRAM_NAME} install. To check on things:
  {PROGRAM_NAME} status   — is this project indexed and healthy?
  {PROGRAM_NAME} daemon   — show or stop the background MCP server

(Running it directly only does something when an MCP client drives it over stdin.)
"
    )
});
