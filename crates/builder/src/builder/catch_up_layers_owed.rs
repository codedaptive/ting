use super::finish_action::FinishRoute;

pub(super) fn catch_up_layers_owed(route: &FinishRoute, ok: bool) -> bool {
    ok && *route == FinishRoute::Settle
}
