//! The source and proven back-references retained from one cluster.
use tool_explore_session::ExploreLineRange;
use tool_explore_source::SourcePart;
pub struct ClusterRender {
    pub parts: Vec<SourcePart>,
    pub covered: Vec<ExploreLineRange>,
    pub shrunk: bool,
}
