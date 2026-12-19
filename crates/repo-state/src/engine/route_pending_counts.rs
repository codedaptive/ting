use super::{LayerScope, PendingChangeCounts, PlainScope, SettledScope};
use ::store::StoreError;

type Candidate = Result<Option<PendingChangeCounts>, StoreError>;

pub(crate) fn route_pending_counts(
    scope: Option<SettledScope>,
    watched: Option<&[String]>,
    head_at_recorded: impl FnOnce() -> Result<bool, StoreError>,
    recorded: impl FnOnce(&[String]) -> Candidate,
    layer: impl FnOnce(&LayerScope) -> Candidate,
    plain: impl FnOnce(&PlainScope) -> Candidate,
    whole_tree: impl FnOnce() -> Result<PendingChangeCounts, StoreError>,
) -> Result<PendingChangeCounts, StoreError> {
    let Some(scope) = scope else {
        return whole_tree();
    };
    if let Some(paths) = watched {
        if head_at_recorded()? {
            if let Some(counts) = recorded(paths)? {
                return Ok(counts);
            }
        }
    }
    match scope {
        SettledScope::Layer(scope) => layer(&scope)?,
        SettledScope::Plain(scope) => plain(&scope)?,
    }
    .map_or_else(whole_tree, Ok)
}
