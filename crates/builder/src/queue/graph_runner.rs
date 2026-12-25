use super::lane_of::lane_of;
use super::{GraphTarget, Runner};

pub(super) fn graph_runner(target: &GraphTarget) -> Runner {
    Runner { repo: target.repository.clone(), lane: lane_of(true), root: target.key().layer(), folder: None }
}
