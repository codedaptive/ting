use super::StoreResolution;
use ::shared::{Edge, UnresolvedReference};
#[derive(Debug, Default)]
pub struct ColdResolveOutput {
    pub resolution: StoreResolution,
    pub resolved_edges: Vec<Edge>,
    pub failed_refs: Vec<UnresolvedReference>,
}
