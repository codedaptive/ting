use ::store::{IndexCompletion, LayerState};
use ::tool_support::completeness::{reason_details, Completeness, ReasonKind};
use std::path::Path;

pub(super) fn named_state_completeness(states: &[LayerState]) -> Option<Completeness> {
    let unfinished: Vec<_> = states.iter()
        .filter(|state| state.completion != IndexCompletion::Complete)
        .map(|state| layer_folder(state.layer.path()).to_string_lossy())
        .collect();
    if unfinished.is_empty() {
        return None;
    }
    let names: Vec<&str> = unfinished.iter().map(|name| name.as_ref()).collect();
    let mut completeness = Completeness::default();
    completeness.add(reason_details(ReasonKind::IncompleteIndex, unfinished.len(), &names));
    Some(completeness)
}

fn layer_folder(path: &Path) -> &Path {
    path.parent().map(|parent| parent.parent().unwrap_or(parent)).unwrap_or(path)
}
