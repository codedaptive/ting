//! `McpWiring`: what a harness's MCP entry runs or reaches.

/// The entry's form: `Stdio` runs `command serve --mcp`; `Http` reaches the server at `url`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpWiring {
    Stdio { command: String },
    Http { url: String },
}
