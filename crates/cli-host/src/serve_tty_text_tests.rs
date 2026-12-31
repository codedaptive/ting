// codechi:test rit
use super::serve_tty_text::SERVE_TTY_TEXT;
use ::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_in_the_complete_tty_text() {
    assert_eq!(
        SERVE_TTY_TEXT.to_string(),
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
    );
}

#[test]
fn explains_that_the_agent_starts_the_server() {
    assert!(SERVE_TTY_TEXT
        .starts_with("\nTing MCP server\n\nThis is the MCP server your AI agent"));
    assert!(SERVE_TTY_TEXT.contains("starts automatically — you don't run it yourself.\n"));
    assert!(SERVE_TTY_TEXT.ends_with(
        "(Running it directly only does something when an MCP client drives it over stdin.)\n"
    ));
}
