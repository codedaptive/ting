use super::newest_graph_source::newest_graph_source;
use crate::GraphTarget;
use ::store::registry::RegistryState;

pub(super) fn root_from_nothing(state: &RegistryState, target: &GraphTarget) -> bool {
    target.parent.is_none() && newest_graph_source(state, target).is_none()
}
