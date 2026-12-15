//! What `serve` without `--mcp` prints.

use ::cli_support_terminal::Glyphs;
use ::shared::PROGRAM_NAME;

/// The fork's `serve` info text (src/bin/codegraph.ts, the `serve` action without `--mcp`), as written to
/// stderr without its colour codes, with `glyphs`' info glyph on the hint line as the fork's `info()` prints
/// it; stdout stays clean for any piped use. The tool list is the fork's, under Ting's bare tool names.
pub(crate) fn serve_info_text(glyphs: &Glyphs) -> String {
    format!(
        r#"
Ting MCP Server

{} Use --mcp flag to start the MCP server

To use with Claude Code, add to your MCP configuration:

{{
  "mcpServers": {{
    "ccting": {{
      "command": "{PROGRAM_NAME}",
      "args": ["serve", "--mcp"]
    }}
  }}
}}

Available tools:
  explore   - Primary: source of the relevant symbols for any question
  search    - Search for code symbols
  callers   - Find callers of a symbol
  callees   - Find what a symbol calls
  impact    - Analyze impact of changes
  node      - Get symbol details
  files     - Get project file structure
  status    - Get index status
"#,
        glyphs.info
    )
}
