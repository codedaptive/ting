//! `is_partial_index`: `is_partial_folder` for an open project, kept per state of its index.
//! No sibling test: it needs a real store whose state moves and a real git sparse checkout. The test
//! `partial_folder_index_answer_follows_state` (crates/tessera/tests/tools/partial_folder.rs) proves it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use ::server_core::projects::ProjectHandle;
use ::store::{LayerState, StateRead};

use super::is_partial_folder;
use crate::project::IndexedProject;

/// Each root's last answer, with the index states it was given at.
type Answers = Mutex<HashMap<PathBuf, (Vec<LayerState>, bool)>>;

static ANSWERS: OnceLock<Answers> = OnceLock::new();

pub fn is_partial_index(project: &IndexedProject) -> bool {
    if project.has_base() {
        return false;
    }
    let root = ProjectHandle::root(project);
    let states = match project.graph().store().read_one_state(|_| Ok(())) {
        Ok(StateRead::Read { states, .. } | StateRead::Unsettled { states }) => states,
        Err(_) => return is_partial_folder(root),
    };
    let answers = ANSWERS.get_or_init(Mutex::default);
    if let Some((seen, partial)) = lock(answers).get(root) {
        if *seen == states {
            return *partial;
        }
    }
    let partial = is_partial_folder(root);
    lock(answers).insert(root.to_path_buf(), (states, partial));
    partial
}

/// The answers, whether or not a thread panicked holding them: each entry is written whole, so none is torn.
fn lock(answers: &Answers) -> MutexGuard<'_, HashMap<PathBuf, (Vec<LayerState>, bool)>> {
    answers.lock().unwrap_or_else(PoisonError::into_inner)
}
