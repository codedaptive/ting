//! A source snapshot's ranges, clusters and exact-body focus sites, all call-local.
use crate::{ExploreCluster, ExploreRange};
use tool_explore_session::ExploreLineRange;
use tool_explore_source::SourceView;
pub(crate) struct ClusterPlan<'a> {
    pub path: String,
    pub view: SourceView<'a>,
    pub raw_view: SourceView<'a>,
    pub ranges: Vec<ExploreRange>,
    pub clusters: Vec<ExploreCluster>,
    pub oversize: Vec<ExploreRange>,
    pub gap: u32,
    pub served: Vec<ExploreLineRange>,
    pub pinned: bool,
    pub exact_focus: Vec<(ExploreLineRange, Vec<u32>)>,
}
