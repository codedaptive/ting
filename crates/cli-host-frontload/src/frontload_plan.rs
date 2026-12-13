//! `FrontloadPlan`: what the prompt hook front-loads for a prompt (fork `FrontloadPlan`, `directory.ts` :843).

use std::path::PathBuf;

/// What the hook does for a prompt issued from a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontloadPlan {
    /// The project to open, explore and inject; `None` when no single project is clear (none indexed, or several
    /// indexed sub-projects and the prompt names none of them).
    pub explore_root: Option<PathBuf>,
    /// Indexed sub-projects for a "pass `projectPath`" nudge: the others beside `explore_root`, or all of them when
    /// `explore_root` is `None`.
    pub nudge_projects: Vec<PathBuf>,
    /// The plan came from scanning down into sub-projects (the working directory is under no index), so a
    /// follow-up `explore` needs an explicit `projectPath`.
    pub via_sub_scan: bool,
}
