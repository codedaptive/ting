use super::Lane;

pub(super) fn lane_of(layered: bool) -> Lane {
    if layered { Lane::Overlay } else { Lane::Base }
}
