//! `run_prompt_hook`: the prompt hook's work after its arguments (fork `codegraph.ts` :1697-1858 at `4fdda779`).

use std::io::{Read, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use ::cli_support_terminal::Glyphs;

use super::context_nudge::context_nudge;
use super::front_load::front_load;
use cli_host_frontload::{FrontloadPlan};
use cli_hook_api::FrontloadProbes;
use cli_host_prompts::Gate;
use cli_hook_api::HookEngine;
use cli_host_prompts::hook_plan;

/// Reads Claude Code's `UserPromptSubmit` payload (`{prompt, cwd, ...}` JSON) from `input` and, for a prompt with
/// an index in reach, writes a `<ccting_context>` block on `out` for Claude to add to the agent's context: the
/// explore answer for a structural prompt, or the indexed symbols a prose prompt's words match. The hook must never
/// break the user's prompt: every failure (a payload that does not parse, a prompt that is not the user's or has
/// nothing the index verifies, no index, an index that cannot be opened, an explore error, a panic) ends with nothing
/// written on `out` and 0. A caught panic's message, which the fork's silent `catch` never prints, goes to the stderr
/// of the process that ran the hook (the machine server, through Rust's panic hook), not to `err` and so not into the
/// hook's answer. `cwd` is the directory the hook was launched in. `planned` is the plan already made for this
/// payload (`hook_plan`'s result, `None` inside included), used as it is; with none, the hook plans the payload it
/// reads through `probes`.
#[allow(clippy::too_many_arguments)] // The fixed entry: the payload, its plan, its probes and its outputs.
pub fn run_prompt_hook(
    cwd: &Path,
    input: &mut dyn Read,
    planned: Option<Option<(Gate, FrontloadPlan)>>,
    probes: &dyn FrontloadProbes,
    engine: &dyn HookEngine<search_api::SegmentMatch>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let _ = catch_unwind(AssertUnwindSafe(|| hook(cwd, input, planned, probes, engine, glyphs, out, err)));
    0
}

#[allow(clippy::too_many_arguments)] // `run_prompt_hook`'s arguments, passed on.
fn hook(
    cwd: &Path,
    input: &mut dyn Read,
    planned: Option<Option<(Gate, FrontloadPlan)>>,
    probes: &dyn FrontloadProbes,
    engine: &dyn HookEngine<search_api::SegmentMatch>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) {
    // A read error keeps what arrived before it, as the fork's stream `error` handler does.
    let mut raw = Vec::new();
    let _ = input.read_to_end(&mut raw);
    let Some((gate, plan)) = planned.unwrap_or_else(|| hook_plan(cwd, &raw, probes)) else {
        return;
    };
    let text = match &plan.explore_root {
        Some(root) => front_load(cwd, &gate, &plan, root, engine, glyphs, err),
        None if plan.nudge_projects.is_empty() => None,
        // Several indexed sub-projects and none a clear match: say they exist rather than guess one.
        None => Some(format!(
            "<ccting_context note=\"Ting is available for this workspace's indexed sub-projects — query one by \
             passing projectPath to explore.\">\n{}</ccting_context>\n",
            context_nudge(
                &plan.nudge_projects,
                "This workspace's Ting indexes live in sub-projects. To use Ting, call explore \
                 with the projectPath of the relevant one:"
            )
        )),
    };
    if let Some(text) = text {
        let _ = out.write_all(text.as_bytes());
    }
}
