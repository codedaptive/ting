//! Rendered text and its source coordinates; transformed signatures need separate proof before entering dedup history.
use tool_explore_session::ExploreLineRange;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourcePart {
    pub range: ExploreLineRange,
    pub text: String,
}
