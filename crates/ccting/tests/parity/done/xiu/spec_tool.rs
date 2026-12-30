//! One tool of the Xiu spec, as the Done 11 check names it.
use super::XiuOwner;

/// A spec tool: its row id (`A1`), spec name (`symbol`), MCP name (`symbol`), the spec line that defines
/// it (`:13`) and who owns a failed listing, and a failed answer unless judge_unserved names the answer's own owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecTool {
    pub row: &'static str,
    pub spec_name: &'static str,
    pub mcp_name: &'static str,
    pub spec_line: &'static str,
    pub owner: XiuOwner,
}
