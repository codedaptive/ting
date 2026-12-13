//! `PlanMemo`: the one front-load plan `PromptHookCliCommand` keeps between `own_index_root` and `answer`.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use ::server_core::protocol::CliCommandRequest;

use super::planned::Planned;

/// A slot for one plan and the request it was made for. Keeping a plan replaces the one held; taking empties the
/// slot whatever it held. A lock poisoned by a panic elsewhere still holds a whole slot, so it is used as it is.
#[derive(Default)]
pub struct PlanMemo {
    slot: Mutex<Option<(PlanKey, Planned)>>,
}

/// What a plan depends on in a request: where it was launched, its payload, its data folder and the home the
/// probes refuse to scan.
#[derive(PartialEq)]
struct PlanKey {
    launch_dir: PathBuf,
    stdin: String,
    folder: Option<String>,
    home: Option<PathBuf>,
}

impl PlanMemo {
    /// Holds `planned` as the plan for `request` with the home `home`, in place of any plan held.
    pub fn keep(&self, request: &CliCommandRequest, home: Option<PathBuf>, planned: Planned) {
        *self.slot.lock().unwrap_or_else(PoisonError::into_inner) = Some((plan_key(request, home), planned));
    }

    /// Empties the slot and returns the plan it held when that plan was kept for the same launch directory, stdin
    /// (none counts as empty), data folder and home; None otherwise, and None when nothing was held.
    pub fn take(&self, request: &CliCommandRequest, home: Option<PathBuf>) -> Option<Planned> {
        let kept = self.slot.lock().unwrap_or_else(PoisonError::into_inner).take()?;
        (kept.0 == plan_key(request, home)).then_some(kept.1)
    }
}

fn plan_key(request: &CliCommandRequest, home: Option<PathBuf>) -> PlanKey {
    PlanKey {
        launch_dir: request.launch_dir.clone(),
        stdin: request.stdin.clone().unwrap_or_default(),
        folder: request.folder.clone(),
        home,
    }
}
