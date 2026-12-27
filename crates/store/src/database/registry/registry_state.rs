use super::{GraphRecord, BranchNewest, OwnLayerRecord, JobRecord, LeaseRecord};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryState {
    pub graphs: Vec<GraphRecord>,
    pub branches: Vec<BranchNewest>,
    pub own_layers: Vec<OwnLayerRecord>,
    pub jobs: Vec<JobRecord>,
    pub rebuilt_at: Option<i64>,
    pub leases: Vec<LeaseRecord>,
}
