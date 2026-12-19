use super::cold_route::ColdRoute;

pub(crate) fn pick_cold_route(held: bool, cancelled: bool, peak_fits: impl FnOnce() -> bool) -> ColdRoute {
    match (held, cancelled) {
        (false, _) => ColdRoute::Streamed,
        (true, true) => ColdRoute::Discard,
        (true, false) if peak_fits() => ColdRoute::InMemory,
        (true, false) => ColdRoute::Flush,
    }
}
