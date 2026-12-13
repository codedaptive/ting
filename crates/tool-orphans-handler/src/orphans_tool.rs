//! `OrphansTool`: the server's `orphans` tool.

use ::tool_support::registry::ProjectTool;

/// Serves `handle_orphans` (fork extension.ts `orphansTool.handle`) through project admission. Orphans has no
/// nearest-root rule: the fork answers from the project root `getCodeGraph` resolved.
pub struct OrphansTool {
    pub project: ProjectTool,
}
