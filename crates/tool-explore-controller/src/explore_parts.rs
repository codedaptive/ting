//! `explore_parts`: explore's answer read in one state of the index, caught up once first when the read showed a
//! stale file or a moved revision (never a moved revision of a copied-in index), its guidance and unsettled reads
//! included, with the emission of the read it answers from.
use crate::explore_parts_answer::answer;
use crate::explore_parts_read::read_explore;
use crate::explore_parts_settled::settled;
use ::server_core::protocol::{FreshSync, ToolResult};
use serde_json::{Map, Value};
use server_core::projects::ProjectHandle;
use shared::FileRecord;
use std::cell::RefCell;
use store::StateRead;
use tool_explore_budget::ExploreAnswer;
use tool_explore_session::{ExploreEmission, ExploreProjectState};
use tool_support_answers::OneStateAnswer;
use tool_support_project::IndexedProject;
use tool_support_revision::{catch_up, RevisionMove};

/// One read of explore's answer in one state of the index, with the records of its used files and whether the index's
/// copied-in mark is set and, when it settled with an answer, the used files that differ on disk or are gone from it;
/// and the move of the folder's revision from the one recorded.
pub(super) type ExploreRead =
    (StateRead<Result<(ExploreAnswer, Vec<FileRecord>, bool), String>>, Vec<String>, Option<RevisionMove>);

/// What one read of `explore_parts` answers from: explore's own read, or the catch-up guidance of an index layer not
/// caught up over its base's new revision with the folder's revision move.
pub(super) enum Settled {
    Explore(ExploreRead),
    Guidance(StateRead<OneStateAnswer>, Option<RevisionMove>),
}

/// Builds explore's answer to `query` in one state of `project`'s index (`IndexedProject::read_state`;
/// SPEC-ting-server rule 54). The used files are those of the answer's file sections
/// (`ExploreAnswer::section_paths`), their records read in the same state (`used_records`). Every read but a failure
/// gives the folder's checked-out revision move from the one its top layer records (`folder_move`: a branch switch or
/// checkout, a folder that has no revision beside a recorded one, or an empty revision while a full write is in
/// flight; never while the index's copied-in mark, read in the same state with `Store::copied_in` or on its own for
/// an unsettled read or the guidance, is set: then no `Folder:` line, no moved files and no catch-up for the
/// revision). When the read settled with a used file that differs on disk or is gone from it (`stale_files`, rule 53),
/// or gave a move whatever it gave (entries, a miss, an unsettled read or the guidance, which a sync of a layer root
/// rebuilds over its base), and `fresh_sync` is lent, the root is caught up once (`catch_up`, rule 55) and the same
/// read runs once more; the answer is then that second read's in full, its stale files, emission and diagnostics, so
/// a file the catch-up did not bring level (a gone file the sync did not drop included) is still left out and listed
/// stale. Otherwise the first read is answered, with no sync. When the read answered still shows the revision moved,
/// its stale files are the used files that differ on disk or are gone from it, then the used files that differ from
/// the recorded revision not already listed (`stale_with_moved`). The build may run up to `STATE_READ_TRIES` times in
/// each read, so it changes nothing outside the call; its `CCTING_EXPLORE_DEBUG` diagnostics are written once, for
/// the read answered. A settled answer ends, after a blank line, with a `Stale: <path>` line for each stale used file,
/// then, when the read answered still shows the revision moved, one `Folder: <revision>` line naming the folder's own
/// revision (`Folder: no revision` when it has none), then the `Index:` lines of the state it was read from; an answer
/// caught up has no `Folder:` line. The emission it returns has `response_bytes` counting the whole text this returns
/// (a tokens-saved line the caller opens the answer with afterwards is not counted), and the paths of the answered
/// read's file sections, in order, are noted into `files` for that estimate (`answer`). The explore text goes to `one_state_text_with_folder` as the `tail` it keeps whole, never as the `body` it cuts at the
/// generic output cap: explore bounds its own text (`finish_explore`'s ceiling), and a cut would drop source the
/// emission records as delivered. When, after either read whatever it gave, an index layer is not caught up over its
/// base's new revision (`stale_layer_read`; rule 11), the answer is `stale_layer_answer`'s guidance with the stack's
/// states, its `Folder:` line when the revision moved, no completeness of its own and no emission: never an answer
/// from the layer as it stands or from the base alone, and no files noted. Otherwise a failed build or store error is the call's failure,
/// with no `Index:` line, no emission and no files noted. A read that never settled answers
/// `one_state_text_with_folder`'s unsettled text (`cut-short`, and `incomplete-index` when a last state seen is not
/// complete), its `Folder:` line when the revision moved, with no rows, no emission and no files noted.
pub fn explore_parts(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
    fresh_sync: Option<&dyn FreshSync>,
    files: &RefCell<Vec<String>>,
) -> (ToolResult, Option<ExploreEmission>) {
    let read = || settled(project, read_explore(project, query, args, prior, node_listed));
    let first = match read() {
        Ok(first) => first,
        Err(done) => return done,
    };
    let behind = match &first {
        Settled::Explore((_, stale, moved)) => !stale.is_empty() || moved.is_some(),
        Settled::Guidance(_, moved) => moved.is_some(),
    };
    let Some(fresh_sync) = fresh_sync.filter(|_| behind) else {
        return answer(project.root(), first, files);
    };
    catch_up(project, fresh_sync);
    match read() {
        Ok(second) => answer(project.root(), second, files),
        Err(done) => done,
    }
}
