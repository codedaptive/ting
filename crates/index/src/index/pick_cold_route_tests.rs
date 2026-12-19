// codechi:test zut
use super::cold_route::ColdRoute::*;
use super::pick_cold_route::pick_cold_route;

#[test]
fn zut_pick_cold_route() {
    for (label, held, cancelled, fits, expected) in [
        ("(a) does not fit: streamed, nothing held", false, false, None, Streamed),
        ("streamed, cancelled", false, true, None, Streamed),
        ("(a) fits, (b) does not: held bundles flushed, disk path", true, false, Some(false), Flush),
        ("both fit", true, false, Some(true), InMemory),
        ("held, cancelled", true, true, None, Discard),
    ] {
        let route = pick_cold_route(held, cancelled, || fits.expect(label));
        assert_eq!(route, expected, "{label}");
    }
}
