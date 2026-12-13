//! `caveat_lines`: what a blast report cannot see or vouch for.

use super::plural::plural;
use tool_blast_radius::BlastReport;

/// Deleted or unindexed paths named in a caveat line.
const MAX_CAVEAT_PATHS: usize = 5;

/// The fork's `caveatLines` (render.ts:255-273): deleted and unindexed files, so "no dependents" is not read as
/// "safe", and the dependents marked questionable.
pub(crate) fn caveat_lines(r: &BlastReport) -> Vec<String> {
    let mut out = Vec::new();
    if !r.deleted.is_empty() {
        out.push(format!(
            "⚠️ {} ({}) — their dependents cannot be computed from a graph built at this commit, since the files are gone from it.",
            plural(r.deleted.len(), "deleted file"),
            first_paths(&r.deleted)
        ));
    }
    if !r.unindexed.is_empty() {
        out.push(format!(
            "⚠️ {} not in the graph ({}) — no parser claims the extension, or the index predates the file.",
            plural(r.unindexed.len(), "changed file"),
            first_paths(&r.unindexed)
        ));
    }
    // Counts every marked dependent in `impacted`, including those inside changed files and test files, which
    // the module lists leave out. Never set under strict.
    let marked = r.impacted.iter().filter(|s| s.questionable).count();
    if marked > 0 {
        let (verb, them) = if marked == 1 {
            ("is", "it")
        } else {
            ("are", "them")
        };
        out.push(format!(
            "{} reached only through name-matched calls {verb} marked questionable; strict (`--strict`, or `strict: true` over MCP) leaves {them} out.",
            plural(marked, "dependent")
        ));
    }
    out
}

/// The first MAX_CAVEAT_PATHS of `paths`, comma-separated.
fn first_paths(paths: &[String]) -> String {
    paths[..paths.len().min(MAX_CAVEAT_PATHS)].join(", ")
}
