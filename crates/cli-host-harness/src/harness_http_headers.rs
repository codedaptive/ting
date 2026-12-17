//! `Harness::http_headers`: the headers an HTTP MCP entry sends, as each harness's config fills them.

use super::harness::Harness;

impl Harness {
    /// `Ccting-Launch-Dir`, `Ccting-Tools` and `Ccting-Session`, each with the value the harness fills from the
    /// session, or None for a harness that gets the `serve --mcp` entry instead.
    /// `Ccting-Session` carries the codeteam session the entry's session runs in (`CODETEAM_SESSION`, empty when unset).
    /// - Claude expands `${PWD}` and `${VAR:-default}` in its config (server spec item 21).
    /// - Codex's `env_http_headers` reads each named variable from the session's environment.
    /// - Grok Build takes only fixed header values.
    /// - Cursor's `mcp.json` has no `${PWD}` (its `${workspaceFolder}` is the workspace, not the session's launch dir),
    ///   so it cannot fill `Ccting-Launch-Dir` (server spec item 21). Install spec item 9: "A harness whose config cannot
    ///   fill the headers from the session's environment (`${PWD}`) gets `serve --mcp`".
    pub fn http_headers(self) -> Option<[(&'static str, &'static str); 3]> {
        match self {
            Harness::Claude => Some([
                ("Ccting-Launch-Dir", "${PWD}"),
                ("Ccting-Tools", "${CCTING_MCP_TOOLS:-}"),
                ("Ccting-Session", "${CODETEAM_SESSION:-}"),
            ]),
            Harness::Codex => Some([
                ("Ccting-Launch-Dir", "PWD"),
                ("Ccting-Tools", "CCTING_MCP_TOOLS"),
                ("Ccting-Session", "CODETEAM_SESSION"),
            ]),
            Harness::Grok | Harness::Cursor => None,
        }
    }
}
