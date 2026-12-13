//! Selected whole bodies and source windows, with the body budget already charged.
use std::collections::{HashMap, HashSet};
use tool_explore_session::ExploreLineRange;
#[derive(Default)]
pub(crate) struct AdaptiveBodies {
    pub ids: HashSet<String>,
    pub windows: HashMap<String, Vec<ExploreLineRange>>,
    pub chars: usize,
}
