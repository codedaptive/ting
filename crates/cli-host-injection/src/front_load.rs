//! `front_load`: what the hook injects for the project it front-loads (fork `codegraph.ts` :1764-1845 at
//! `4fdda779`, the body of `if (plan.exploreRoot)`).

use std::io::Write;
use std::path::Path;

use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use ::tool_support::text::trim_js_whitespace;

use cli_host_frontload::FrontloadPlan;
use cli_host_prompts::Gate;
use super::hook_engine::HookEngine;
use super::segment_context::segment_context;
use super::structural_context::structural_context;

/// The context block for `root`, or `None`. HIGH tier: a structural keyword, or a code-shaped token that names
/// something in this index, gets the explore answer for the prompt. MEDIUM tier, for any other prompt: once the
/// segment vocab is usable, the prose words' verified segment matches get a list of those symbols. Nothing is
/// answered for a rebuild in another process (it holds only part of the graph), an index that does not open, an
/// explore error or blank answer, an unusable vocab (the fork's `noop-vocab-empty`) or no match (`noop-unverified`).
/// A rebuild that starts after the open is only warned about on `err`, which the CLI drops. The hook lets go of the
/// index before the block is built.
pub(super) fn front_load(
    cwd: &Path,
    gate: &Gate,
    plan: &FrontloadPlan,
    root: &Path,
    engine: &dyn HookEngine,
    glyphs: &Glyphs,
    err: &mut dyn Write,
) -> Option<String> {
    if engine.rebuild_in_progress(root) {
        return None;
    }
    let index = engine.open(root)?;
    if engine.rebuild_in_progress(root) {
        let c = &glyphs.colors;
        let _ = writeln!(
            err,
            "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from \
             the part of the index it has rebuilt so far.",
            c.paint(c.yellow, glyphs.warn)
        );
    }
    let verified = gate.keyworded || gate.code_tokens.iter().any(|t| index.has_symbol(t));
    let answer = verified.then(|| index.explore(&gate.prompt, cwd));
    // The vocab is read only for the MEDIUM tier, and matching runs only on a vocab it reports usable.
    let matches =
        if verified || !index.segment_vocab_usable() { Vec::new() } else { index.segment_matches(&gate.prose_words) };
    index.close();
    match answer {
        // Blank as JavaScript's `trim` sees it.
        Some(a) => (!a.is_error && !trim_js_whitespace(&a.text).is_empty())
            .then(|| structural_context(&a.text, plan, root)),
        None => (!matches.is_empty()).then(|| segment_context(&matches, plan, root)),
    }
}
