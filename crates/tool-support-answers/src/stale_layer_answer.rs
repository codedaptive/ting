//! `stale_layer_answer`: the answer of a layer not yet caught up over its base's new revision.

use graph_data::{LayerId, LayerState};
use store_types::StateRead;

use crate::one_state_answer::OneStateAnswer;
use tool_support_completeness::{reason_details, Completeness, ReasonKind};
use tool_support_state::layer_folder;

/// The shared answer for an index layer whose base has moved past the revision it was built over and which is not
/// caught up yet (SPEC-codegraph-server rule 11, No mixed revisions): guidance in place of entries (rule 53) that
/// names `behind`, the layer that is behind, with `states`, the stack's layer states, top first. Its `tail` is "The
/// index layer for <folder> is being brought up to date over its base's new revision <rev>, so it has no answer yet:
/// call again shortly." When `judged` (the answers rule 45 names), its completeness has the one `not-run` reason
/// (rule 46) "query not run: the index layer for <folder> is being brought up to date over its base's new revision
/// <rev>"; otherwise it has none. `<folder>` is the folder `behind`'s index belongs to (`layer_folder`). `<rev>` is
/// the revision recorded by the state directly after `behind`'s in `states`: the layer directly under it, which it is
/// brought up to date over. When `behind` is not in `states` or is its last layer, or the layer under it records no
/// revision or an empty one, both texts end at "new revision" with no `<rev>`. Used through `stale_layer_read` by
/// tool-support's one-state reads, explore and orphans. It is also the answer for the server's opener to give when a
/// catch-up does not finish within the call's time bound (the server does not call it yet); rendered with
/// `one_state_text` or `one_state_json`, with no stale files.
pub fn stale_layer_answer(behind: &LayerId, states: Vec<LayerState>, judged: bool) -> StateRead<OneStateAnswer> {
    let catching_up = catching_up(behind, &states);
    let tail = format!("The {catching_up}, so it has no answer yet: call again shortly.");
    let completeness = judged.then(|| {
        let mut not_run = Completeness::default();
        not_run.add(reason_details(ReasonKind::NotRun, 0, &[&format!("the {catching_up}")]));
        not_run
    });
    StateRead::Read {
        value: OneStateAnswer::Answer { body: String::new(), tail, completeness, used: Vec::new() },
        states,
    }
}

/// "index layer for <folder> is being brought up to date over its base's new revision", naming `behind`'s folder,
/// with " <rev>" when the layer directly under `behind` in `states` records a non-empty revision.
fn catching_up(behind: &LayerId, states: &[LayerState]) -> String {
    let under = states.iter().skip_while(|state| state.layer != *behind).nth(1);
    let revision = match under.and_then(|state| state.recorded_revision.as_deref()) {
        Some(rev) if !rev.is_empty() => format!(" {rev}"),
        _ => String::new(),
    };
    format!(
        "index layer for {} is being brought up to date over its base's new revision{revision}",
        layer_folder(behind.path()).display()
    )
}
