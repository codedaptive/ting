//! `front_load`: what the hook injects for the project it front-loads (fork `codegraph.ts` :1764-1845 at
//! `4fdda779`, the body of `if (plan.exploreRoot)`).

use std::io::Write;
use std::path::Path;

use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use ::tool_support::text::trim_js_whitespace;

use super::frontload::FrontloadPlan;
use super::gate::Gate;
use super::hook_engine::HookEngine;
use super::segment_context::segment_context;
use super::stale_index_mark::STALE_INDEX_MARK;
use super::structural_context::structural_context;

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
    let moved = index.head_moved();
    let verified = gate.keyworded || gate.code_tokens.iter().any(|t| index.has_symbol(t));
    let answer = verified.then(|| index.explore(&gate.prompt, cwd));
    let matches =
        if verified || !index.segment_vocab_usable() { Vec::new() } else { index.segment_matches(&gate.prose_words) };
    index.close();
    let block = match answer {
        Some(a) => (!a.is_error && !trim_js_whitespace(&a.text).is_empty())
            .then(|| structural_context(&a.text, plan, root)),
        None => (!matches.is_empty()).then(|| segment_context(&matches, plan, root)),
    }?;
    Some(if moved { format!("{STALE_INDEX_MARK}\n\n{block}") } else { block })
}
