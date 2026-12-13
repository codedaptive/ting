//! `answer_stale_layer`: a navigation command's answer when its one-state read failed over an index layer not yet
//! caught up over its base's new revision (SPEC-ting-server rules 11 and 53).
//! No sibling test: it needs a real overlay whose base has moved, which no unit test has.
//! `stale_layer_read`'s tools integration test `zit_stale_pin_answers_guidance`
//! (crates/tessera/tests/tools/tool_support_open_indexed_project_over.rs) proves the guidance text this writes, and
//! `zit_moved_base_whose_catch_up_cannot_finish_answers_guidance` (crates/tessera/tests/server/overlay_opener.rs)
//! drives this writer through the CLI.

use ::store::StoreError;
use ::tool_support::handlers::{one_state_json, one_state_text, stale_layer_read};
use ::tool_support::project::IndexedProject;
use std::io::Write;

/// After `project`'s read failed with `error`: when an overlay layer is not caught up over its base's new revision
/// (`stale_layer_read`), writes the tools' guidance in place of entries to `out` and succeeds, the command's status
/// being 0. Text (`one_state_text`): the guidance naming the layer, one blank line, the `not-run` completeness line
/// when `judged` (an answer rule 45 names) or the `incomplete-index` one alone from an incomplete index (rule 56),
/// then one `Index:` line per layer. `json` (`one_state_json`): one object of `message`, that `completeness` and
/// `indexState`. No stale files: the guidance used none. When every layer is caught up, fails with `error`'s text,
/// as the command's failure. A failed write is the command's failure.
pub fn answer_stale_layer(
    project: &IndexedProject,
    judged: bool,
    json: bool,
    error: &StoreError,
    out: &mut dyn Write,
) -> Result<(), String> {
    let Some(guidance) = stale_layer_read(project, judged) else {
        return Err(error.to_string());
    };
    let answer = if json { one_state_json(guidance, &[]) } else { one_state_text(guidance, &[]) };
    let text: String = answer.content.into_iter().map(|item| item.text).collect();
    writeln!(out, "{text}").map_err(|error| error.to_string())
}
