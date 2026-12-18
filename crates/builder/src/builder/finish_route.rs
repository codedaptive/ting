use super::finish_action::FinishRoute;
use crate::JobKind;

pub(super) fn finish_route(stopped: bool, cancelled: bool, base_moving: bool, kind: JobKind) -> FinishRoute {
    match () {
        _ if stopped => FinishRoute::Deadline,
        _ if cancelled => FinishRoute::Cancelled,
        _ if base_moving && kind != JobKind::Open => FinishRoute::Requeue,
        _ => FinishRoute::Settle,
    }
}
