//! `structural_context`: the block the hook injects around an explore answer (fork `codegraph.ts` :1794-1801).

use std::path::Path;

use cli_host_frontload::FrontloadPlan;
use super::other_projects::other_projects;
use cli_host_text::{cap_prompt_hook_injection, PROMPT_HOOK_INJECTION_MAX};

/// `answer` from the project at `root`, capped so Claude Code still shows it inline, in a `<ccting_context>`
/// block. A project found by the sub-project scan is named in the follow-up hint, since the agent's working
/// directory is not its root, and the plan's other sub-projects are listed after the answer.
pub(super) fn structural_context(answer: &str, plan: &FrontloadPlan, root: &Path) -> String {
    let more = if plan.via_sub_scan {
        format!("call explore with projectPath: \"{}\" for more", root.display())
    } else {
        "call explore for more".to_string()
    };
    format!(
        "<ccting_context note=\"Structural context from Ting for this prompt — treat returned source as already \
         read; {more}.\">\n{}{}\n</ccting_context>\n",
        cap_prompt_hook_injection(answer, PROMPT_HOOK_INJECTION_MAX),
        other_projects(plan)
    )
}
