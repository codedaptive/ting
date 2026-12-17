//! `is_partial_index`: `is_partial_folder` for an open project, kept per state of its index.
//! No sibling test: it needs a real store whose state moves and a real git sparse checkout. The test
//! `partial_folder_index_answer_follows_state` (crates/tessera/tests/tools/partial_folder.rs) proves it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use ::tool_protocol::ProjectHandle;
use graph_data::LayerState;
use graph_data::StateRead;

use crate::is_partial_folder;

/// Each root's last answer, with the index states it was given at.
type Answers = Mutex<HashMap<PathBuf, (Vec<LayerState>, bool)>>;

static ANSWERS: OnceLock<Answers> = OnceLock::new();

/// Whether the project's root is a partial folder (`is_partial_folder`), answered again only when the index's state
/// moves: its layers' recorded revisions, write counts or completion (SPEC-codegraph-server rule 52; completion is
/// rule 56's mark), read by the store's `read_one_state`, which leaves the graph's error slot alone, so a store error
/// a read of the answer met is still there for the answer. A git working copy's answer costs one read of its index
/// (`is_partial_folder`), so at an unchanged state the stored answer is given with no read; a sparse-checkout change
/// that leaves the index's state as it was is seen at the next index write. When the state cannot be read, the answer
/// is computed and not stored. The lock is not held while the folder is read.
pub fn is_partial_index(project: &dyn ProjectHandle) -> bool {
    let root = project.root();
    let states = match graph_api::snapshot(project.graph(), || Ok::<_, graph_data::GraphError>(())) {
        Ok(StateRead::Read { states, .. } | StateRead::Unsettled { states }) => states,
        Err(_) => return is_partial_folder(project.vcs().as_ref(), project.sources(), root),
    };
    let answers = ANSWERS.get_or_init(Mutex::default);
    if let Some((seen, partial)) = lock(answers).get(root) {
        if *seen == states {
            return *partial;
        }
    }
    let partial = is_partial_folder(project.vcs().as_ref(), project.sources(), root);
    lock(answers).insert(root.to_path_buf(), (states, partial));
    partial
}

/// The answers, whether or not a thread panicked holding them: each entry is written whole, so none is torn.
fn lock(answers: &Answers) -> MutexGuard<'_, HashMap<PathBuf, (Vec<LayerState>, bool)>> {
    answers.lock().unwrap_or_else(PoisonError::into_inner)
}
