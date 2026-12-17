// codechi:test zut
use super::serve_info_text::serve_info_text;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::UNICODE_GLYPHS;
use ::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_in_the_complete_info_text() {
    for glyphs in [&ASCII_GLYPHS, &UNICODE_GLYPHS] {
        let text = serve_info_text(glyphs);
        let config: serde_json::Value =
            serde_json::from_str(&text[text.find('{').unwrap()..=text.rfind('}').unwrap()])
                .unwrap();
        assert_eq!(config["mcpServers"]["ccting"]["command"], PROGRAM_NAME);
        assert_eq!(
            text,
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
        );
    }
}

#[test]
fn tells_how_to_start_the_server_and_how_to_configure_a_client() {
    let text = serve_info_text(&UNICODE_GLYPHS);
    assert!(
        text.starts_with("\nTing MCP Server\n\nℹ Use --mcp flag to start the MCP server\n")
    );
    assert!(text.contains("      \"args\": [\"serve\", \"--mcp\"]\n"));
    assert!(text.contains("Available tools:\n  explore   - Primary: source of the relevant symbols for any question\n"));
    assert!(text.ends_with("  status    - Get index status\n"));
}

#[test]
fn the_info_line_takes_the_terminals_glyph() {
    let text = serve_info_text(&ASCII_GLYPHS);
    assert!(
        text.starts_with("\nTing MCP Server\n\n[i] Use --mcp flag to start the MCP server\n")
    );
    assert!(text.is_ascii());
}
