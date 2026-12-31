use super::{ColdResolveOutput, StoreResolution};
use ::shared::{Edge, UnresolvedReference};
#[derive(Default)]
pub(super) struct ColdTally {
    pub(super) resolution: StoreResolution,
    pub(super) resolved_edges: Vec<Edge>,
    pub(super) failed_refs: Vec<UnresolvedReference>,
}
impl ColdTally {
    pub(super) fn into_output(mut self) -> ColdResolveOutput {
        self.failed_refs.sort_unstable_by_key(|r| r.row_id);
        ColdResolveOutput {
            resolution: self.resolution,
            resolved_edges: self.resolved_edges,
            failed_refs: self.failed_refs,
        }
    }
}
