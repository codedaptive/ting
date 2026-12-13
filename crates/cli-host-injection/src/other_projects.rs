//! `other_projects`: the plan's other sub-projects, listed after the hook's answer (fork `codegraph.ts` :1774-1776
//! at `4fdda779`).

use super::context_nudge::context_nudge;
use cli_host_frontload::FrontloadPlan;

/// Empty when the plan has no other indexed projects; else a newline, then the "pass projectPath" lead and one
/// `projectPath` line per project in `plan.nudge_projects`, in order.
pub(super) fn other_projects(plan: &FrontloadPlan) -> String {
    if plan.nudge_projects.is_empty() {
        return String::new();
    }
    format!(
        "\n{}",
        context_nudge(&plan.nudge_projects, "Other indexed projects in this workspace — pass projectPath to query them:")
    )
}
