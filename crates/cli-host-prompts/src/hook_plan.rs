//! `hook_plan`: what the prompt hook decides for a payload before it opens any index.

use std::path::Path;

use ::search_segments::extract_prose_candidates;
use serde_json::Value;

use cli_host_frontload::{plan_frontload, FrontloadPlan};
use cli_hook_api::FrontloadProbes;
use super::gate::Gate;
use super::payload_text::payload_text;
use cli_host_text::{extract_code_tokens, has_structural_keyword, is_agent_message, is_cross_session_message, is_task_notification, strip_system_reminders};

/// The gate's verdict on the prompt of Claude Code's `UserPromptSubmit` payload `raw` (`{prompt, cwd, ...}` JSON)
/// and the front-load plan for it, probed by `probes` from `cwd` joined with the payload's `cwd` (just `cwd` when the
/// payload has none). `None` for a payload that does not parse or is `null`, or a prompt the gate leaves alone; the
/// prompt is gated with its system reminders stripped.
pub fn hook_plan(cwd: &Path, raw: &[u8], probes: &dyn FrontloadProbes) -> Option<(Gate, FrontloadPlan)> {
    // `null.prompt` throws in the fork, which ends the hook as silently as a payload that does not parse.
    let payload = serde_json::from_str::<Value>(&String::from_utf8_lossy(raw)).ok().filter(|p| !p.is_null())?;
    let gate = gate(strip_system_reminders(&payload_text(payload.get("prompt"))))?;
    let payload_cwd = payload_text(payload.get("cwd"));
    let start = if payload_cwd.is_empty() { cwd.to_path_buf() } else { cwd.join(payload_cwd) };
    let plan = plan_frontload(&start, &gate.prompt, probes);
    Some((gate, plan))
}

/// The prompt the hook acts on, or `None` for one it leaves alone: empty, an envelope the host or another agent
/// wrote, or one with no structural keyword, no code-shaped token and no prose word worth a symbol lookup. A
/// prose-only prompt passes, as in the fork, for the MEDIUM tier's segment matches or, at a workspace root, the
/// sub-project nudge.
fn gate(prompt: String) -> Option<Gate> {
    if prompt.is_empty()
        || is_task_notification(&prompt)
        || is_agent_message(&prompt)
        || is_cross_session_message(&prompt)
    {
        return None;
    }
    let keyworded = has_structural_keyword(&prompt);
    let code_tokens = if keyworded { Vec::new() } else { extract_code_tokens(&prompt) };
    let prose_words = if keyworded { Vec::new() } else { extract_prose_candidates(&prompt) };
    (keyworded || !code_tokens.is_empty() || !prose_words.is_empty())
        .then_some(Gate { prompt, keyworded, code_tokens, prose_words })
}
